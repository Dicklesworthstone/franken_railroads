//! Typed region constructors, §33.4 `CapSet` ceilings, the workspace's single
//! `open_child_region` wrapper, dispatch/I/O mask enforcement, effect-free
//! [`WorldCompute`], and [`EvalCap`] (BD-0043.1; plan §33.4, §29.10).
//!
//! # Compile-time boundary proofs
//!
//! ## Case 2 (`release_region_not_constructible`)
//!
//! `ReleaseRegion` is rooted in `frr-release` and is not constructible in
//! `frr-runtime`:
//!
//! ```compile_fail
//! use frr_runtime::region::ReleaseRegion;
//! let _ = std::mem::size_of::<ReleaseRegion>();
//! ```
//!
//! ## Case 5 (`world_compute_no_cx`)
//!
//! Model world execution takes integers, immutable inputs, and a polled
//! cancellation closure — never an `asupersync::Cx`:
//!
//! ```compile_fail
//! use asupersync::Cx;
//! use frr_runtime::region::{WorldCompute, WorldRunner, WorldSliceInput};
//!
//! fn leak_cx(runner: &WorldRunner, cx: &Cx, input: WorldSliceInput) {
//!     let _ = runner.run_slice(cx, input, &mut || false);
//! }
//! ```
//!
//! ## `EvalCap` cannot cross thread/socket boundaries (`!Send`)
//!
//! ```compile_fail
//! use frr_runtime::region::EvalCap;
//!
//! fn require_send<T: Send>() {}
//! require_send::<EvalCap>();
//! ```
//!
//! ## Compiling control for `WorldRunner::run_slice`
//!
//! ```
//! use frr_runtime::region::{WorldCompute, WorldRunner, WorldSliceInput};
//!
//! let compute = WorldCompute::new(7);
//! let runner = WorldRunner::new(compute);
//! let out = runner.run_slice(
//!     WorldSliceInput { world_id: 7, max_steps: 4, seed: 99 },
//!     &mut || false,
//! );
//! assert_eq!(out.steps_executed, 4);
//! assert!(!out.cancelled);
//! ```

use core::fmt;
use core::marker::PhantomData;
use std::rc::Rc;

use asupersync::Cx;
use asupersync::cx::cap::{CapSet, CapSetRuntimeMask, HasSpawn, SubsetOf};
use asupersync::cx::{
    CapabilityLayerSnapshot, CapabilitySnapshot, ChildRegionOpening, ChildRegionSpec,
};
use frr_core::ids::{CellId, PrincipalId};
use frr_core::refusal::RefusalCode;

// ------------------------------------------------------------ §33.4 CapSet aliases
//
// Each alias name matches a `[[region]]` row in `registries/regions.toml`
// (stripping the `Caps` suffix) and is audited statically by `xtask check-caps`.
// Order: <SPAWN, TIME, RANDOM, IO, REMOTE>. `REMOTE` is always `false`.

pub type DaemonRegionCaps = CapSet<true, true, false, true, false>;
pub type SessionRegionCaps = CapSet<true, true, false, true, false>;
pub type SweepRegionCaps = CapSet<true, true, false, false, false>;
pub type WorldCaps = CapSet<false, false, false, false, false>;
pub type CellWriterRegionCaps = CapSet<false, false, false, true, false>;
pub type ObjectStoreRegionCaps = CapSet<false, false, false, true, false>;
pub type ProjectionRegionCaps = CapSet<true, false, false, true, false>;
pub type FetchRegionCaps = CapSet<true, true, false, true, false>;
pub type FinanceBridgeRegionCaps = CapSet<true, true, false, true, false>;

// ------------------------------------------------------------ Runtime capability ceilings

/// Runtime representation of a five-bit capability mask `(SPAWN, TIME, RANDOM, IO, REMOTE)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RegionCeiling {
    pub spawn: bool,
    pub time: bool,
    pub random: bool,
    pub io: bool,
    pub remote: bool,
}

impl RegionCeiling {
    pub const fn new(spawn: bool, time: bool, random: bool, io: bool, remote: bool) -> Self {
        Self {
            spawn,
            time,
            random,
            io,
            remote,
        }
    }

    pub const fn as_tuple(self) -> (bool, bool, bool, bool, bool) {
        (self.spawn, self.time, self.random, self.io, self.remote)
    }

    pub const fn from_layer(layer: CapabilityLayerSnapshot) -> Self {
        Self {
            spawn: layer.spawn,
            time: layer.time,
            random: layer.entropy,
            io: layer.io,
            remote: layer.remote,
        }
    }

    pub const fn from_effective(snap: CapabilitySnapshot) -> Self {
        Self::from_layer(snap.effective)
    }

    /// Returns `true` iff every bit enabled in `actual` is permitted by `self`
    /// and `actual.remote` is off (initial topology ban on `REMOTE`).
    pub const fn permits(self, actual: Self) -> bool {
        (!actual.spawn || self.spawn)
            && (!actual.time || self.time)
            && (!actual.random || self.random)
            && (!actual.io || self.io)
            && (!actual.remote || self.remote)
            && !actual.remote
    }

    /// Names of any capability bits in `actual` that exceed `self` (or turn `REMOTE` on).
    pub fn exceeded_bits(self, actual: Self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if actual.spawn && !self.spawn {
            out.push("SPAWN");
        }
        if actual.time && !self.time {
            out.push("TIME");
        }
        if actual.random && !self.random {
            out.push("RANDOM");
        }
        if actual.io && !self.io {
            out.push("IO");
        }
        if actual.remote {
            out.push("REMOTE");
        }
        out
    }
}

/// The nine region kinds constructible inside `frr-runtime` (§33.4).
/// `ReleaseRegion` belongs exclusively to `frr-release` and is intentionally absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RegionKind {
    Daemon,
    Session,
    Sweep,
    World,
    CellWriter,
    ObjectStore,
    Projection,
    Fetch,
    FinanceBridge,
}

impl RegionKind {
    pub const ALL: [Self; 9] = [
        Self::Daemon,
        Self::Session,
        Self::Sweep,
        Self::World,
        Self::CellWriter,
        Self::ObjectStore,
        Self::Projection,
        Self::Fetch,
        Self::FinanceBridge,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Daemon => "DaemonRegion",
            Self::Session => "SessionRegion",
            Self::Sweep => "SweepRegion",
            Self::World => "World",
            Self::CellWriter => "CellWriterRegion",
            Self::ObjectStore => "ObjectStoreRegion",
            Self::Projection => "ProjectionRegion",
            Self::Fetch => "FetchRegion",
            Self::FinanceBridge => "FinanceBridgeRegion",
        }
    }

    /// Declared §33.4 capability ceiling for this region kind.
    pub fn ceiling(self) -> RegionCeiling {
        match self {
            Self::Daemon => RegionCeiling::new(true, true, false, true, false),
            Self::Session => session_ceiling(),
            Self::Sweep => RegionCeiling::new(true, true, false, false, false),
            Self::World => RegionCeiling::new(false, false, false, false, false),
            Self::CellWriter | Self::ObjectStore => {
                RegionCeiling::new(false, false, false, true, false)
            }
            Self::Projection => RegionCeiling::new(true, false, false, true, false),
            Self::Fetch => RegionCeiling::new(true, true, false, true, false),
            Self::FinanceBridge => RegionCeiling::new(true, true, false, true, false),
        }
    }
}

fn session_ceiling() -> RegionCeiling {
    #[cfg(not(feature = "mut-rt-session-gains-remote"))]
    {
        RegionCeiling::new(true, true, false, true, false)
    }
    #[cfg(feature = "mut-rt-session-gains-remote")]
    {
        eprintln!(
            "MUTANT_ACTIVATED: mut-rt-session-gains-remote (SessionRegion ceiling illegally enables REMOTE=1)"
        );
        RegionCeiling::new(true, true, false, true, true)
    }
}

/// Enforcement point at which a capability mask violation was detected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VerificationPoint {
    Construction,
    Dispatch,
    NativeIoBoundary,
    ChildRegionOpen,
}

/// Refusal returned when a region's actual mask exceeds its §33.4 ceiling or
/// violates structural region rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegionCapError {
    CeilingExceeded {
        region: RegionKind,
        at: VerificationPoint,
        ceiling: RegionCeiling,
        actual: RegionCeiling,
        exceeded: Vec<&'static str>,
    },
    RemoteForbidden {
        region: RegionKind,
        at: VerificationPoint,
    },
    SpawnForbidden {
        region: RegionKind,
    },
}

impl fmt::Display for RegionCapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CeilingExceeded {
                region,
                at,
                ceiling,
                actual,
                exceeded,
            } => write!(
                f,
                "{} mask {:?} exceeds ceiling {:?} at {at:?} (bits: {})",
                region.name(),
                actual.as_tuple(),
                ceiling.as_tuple(),
                exceeded.join(",")
            ),
            Self::RemoteForbidden { region, at } => {
                write!(
                    f,
                    "{}: REMOTE capability is forbidden at {at:?}",
                    region.name()
                )
            }
            Self::SpawnForbidden { region } => {
                write!(
                    f,
                    "{}: SPAWN capability required to open child region",
                    region.name()
                )
            }
        }
    }
}

impl std::error::Error for RegionCapError {}

fn verify_mask_against(
    region: RegionKind,
    at: VerificationPoint,
    ceiling: RegionCeiling,
    actual: RegionCeiling,
) -> Result<(), RegionCapError> {
    if ceiling.remote || actual.remote {
        return Err(RegionCapError::RemoteForbidden { region, at });
    }
    if !ceiling.permits(actual) {
        return Err(RegionCapError::CeilingExceeded {
            region,
            at,
            ceiling,
            actual,
            exceeded: ceiling.exceeded_bits(actual),
        });
    }
    Ok(())
}

/// Verify a child region's actual capability mask at task dispatch or at a
/// native I/O boundary (BD-0043.1 Case 4).
pub fn verify_child_mask_at_boundary(
    region: RegionKind,
    at: VerificationPoint,
    actual_mask: RegionCeiling,
) -> Result<(), RegionCapError> {
    #[cfg(feature = "mut-rt-verify-mask-only-at-construction")]
    {
        if matches!(
            at,
            VerificationPoint::Dispatch | VerificationPoint::NativeIoBoundary
        ) {
            eprintln!(
                "MUTANT_ACTIVATED: mut-rt-verify-mask-only-at-construction (skipped runtime mask verification at {at:?} for {})",
                region.name()
            );
            return Ok(());
        }
    }
    let ceiling = region.ceiling();
    verify_mask_against(region, at, ceiling, actual_mask)
}

// ------------------------------------------------------------ Registered constructor sites
//
// Each function below matches one `[[constructor]]` row in `registries/regions.toml`.
// `open_child_region_checked` is the ONLY call site of `Cx::open_child_region` in the
// entire workspace (`xtask check-caps` rejects any second site with
// `caps/unregistered-constructor`).

/// The workspace's single typed wrapper around [`Cx::open_child_region`].
pub fn open_child_region_checked<Caps>(
    cx: &Cx<Caps>,
    target: RegionKind,
    spec: ChildRegionSpec,
) -> Result<ChildRegionOpening<Caps>, RegionCapError>
where
    Caps: HasSpawn + CapSetRuntimeMask,
{
    let effective = RegionCeiling::from_effective(cx.capabilities());
    if !effective.spawn {
        return Err(RegionCapError::SpawnForbidden { region: target });
    }
    let target_ceiling = target.ceiling();
    if target_ceiling.remote || effective.remote {
        return Err(RegionCapError::RemoteForbidden {
            region: target,
            at: VerificationPoint::ChildRegionOpen,
        });
    }
    if !effective.permits(target_ceiling) {
        return Err(RegionCapError::CeilingExceeded {
            region: target,
            at: VerificationPoint::ChildRegionOpen,
            ceiling: effective,
            actual: target_ceiling,
            exceeded: effective.exceeded_bits(target_ceiling),
        });
    }
    Ok(cx.open_child_region(spec))
}

fn restrict_daemon<Parent>(cx: &Cx<Parent>) -> Cx<DaemonRegionCaps>
where
    DaemonRegionCaps: SubsetOf<Parent>,
{
    cx.restrict::<DaemonRegionCaps>()
}

fn restrict_session<Parent>(cx: &Cx<Parent>) -> Cx<SessionRegionCaps>
where
    SessionRegionCaps: SubsetOf<Parent>,
{
    cx.restrict::<SessionRegionCaps>()
}

fn restrict_sweep<Parent>(cx: &Cx<Parent>) -> Cx<SweepRegionCaps>
where
    SweepRegionCaps: SubsetOf<Parent>,
{
    cx.restrict::<SweepRegionCaps>()
}

fn restrict_cell_writer<Parent>(cx: &Cx<Parent>) -> Cx<CellWriterRegionCaps>
where
    CellWriterRegionCaps: SubsetOf<Parent>,
{
    cx.restrict::<CellWriterRegionCaps>()
}

fn restrict_object_store<Parent>(cx: &Cx<Parent>) -> Cx<ObjectStoreRegionCaps>
where
    ObjectStoreRegionCaps: SubsetOf<Parent>,
{
    cx.restrict::<ObjectStoreRegionCaps>()
}

fn restrict_projection<Parent>(cx: &Cx<Parent>) -> Cx<ProjectionRegionCaps>
where
    ProjectionRegionCaps: SubsetOf<Parent>,
{
    cx.restrict::<ProjectionRegionCaps>()
}

fn restrict_fetch<Parent>(cx: &Cx<Parent>) -> Cx<FetchRegionCaps>
where
    FetchRegionCaps: SubsetOf<Parent>,
{
    cx.restrict::<FetchRegionCaps>()
}

fn restrict_finance_bridge<Parent>(cx: &Cx<Parent>) -> Cx<FinanceBridgeRegionCaps>
where
    FinanceBridgeRegionCaps: SubsetOf<Parent>,
{
    cx.restrict::<FinanceBridgeRegionCaps>()
}

// ------------------------------------------------------------ Typed region handles

macro_rules! define_cx_region {
    (
        $(#[$meta:meta])*
        pub struct $name:ident,
        caps = $caps:ty,
        kind = $kind:expr,
        restrict_fn = $restrict:ident
    ) => {
        $(#[$meta])*
        pub struct $name {
            cx: Cx<$caps>,
            ceiling: RegionCeiling,
        }

        impl $name {
            pub const KIND: RegionKind = $kind;

            /// Construct this region by narrowing `parent_cx` to its exact §33.4
            /// `CapSet` ceiling and verifying the resulting effective mask.
            pub fn new<Parent>(parent_cx: &Cx<Parent>) -> Result<Self, RegionCapError>
            where
                $caps: SubsetOf<Parent>,
            {
                let ceiling = Self::KIND.ceiling();
                let cx = $restrict(parent_cx);
                let actual = RegionCeiling::from_effective(cx.capabilities());
                verify_mask_against(Self::KIND, VerificationPoint::Construction, ceiling, actual)?;
                Ok(Self { cx, ceiling })
            }

            pub const fn ceiling(&self) -> RegionCeiling {
                self.ceiling
            }

            pub fn cx(&self) -> &Cx<$caps> {
                &self.cx
            }

            /// Verify both this region's live `Cx` effective mask and an
            /// incoming child execution mask right at dispatch.
            pub fn verify_dispatch(&self, child_actual_mask: RegionCeiling) -> Result<(), RegionCapError> {
                let own_actual = RegionCeiling::from_effective(self.cx.capabilities());
                verify_child_mask_at_boundary(Self::KIND, VerificationPoint::Dispatch, own_actual)?;
                verify_child_mask_at_boundary(Self::KIND, VerificationPoint::Dispatch, child_actual_mask)
            }

            /// Verify both this region's live `Cx` effective mask and an
            /// incoming child execution mask right at a native I/O boundary.
            pub fn verify_native_io(&self, child_actual_mask: RegionCeiling) -> Result<(), RegionCapError> {
                let own_actual = RegionCeiling::from_effective(self.cx.capabilities());
                verify_child_mask_at_boundary(
                    Self::KIND,
                    VerificationPoint::NativeIoBoundary,
                    own_actual,
                )?;
                verify_child_mask_at_boundary(
                    Self::KIND,
                    VerificationPoint::NativeIoBoundary,
                    child_actual_mask,
                )
            }
        }
    };
}

define_cx_region!(
    /// Root daemon region (`1,1,0,1,0`): creates authorized child scopes and pins
    /// deployment and licence lane.
    pub struct DaemonRegion,
    caps = DaemonRegionCaps,
    kind = RegionKind::Daemon,
    restrict_fn = restrict_daemon
);

impl DaemonRegion {
    /// Open a child region through the workspace's single registered
    /// `open_child_region` wrapper.
    pub fn open_child(
        &self,
        target: RegionKind,
        spec: ChildRegionSpec,
    ) -> Result<ChildRegionOpening<DaemonRegionCaps>, RegionCapError> {
        open_child_region_checked(&self.cx, target, spec)
    }
}

define_cx_region!(
    /// Authenticated local RPC session region (`1,1,0,1,0`): per-agent bulkhead
    /// and session handles; never holds raw store handles or release credentials.
    pub struct SessionRegion,
    caps = SessionRegionCaps,
    kind = RegionKind::Session,
    restrict_fn = restrict_session
);

define_cx_region!(
    /// Sweep dispatch region (`1,1,0,0,0`): admits bounded blocking work; caps
    /// and hard counters travel separately from pure world inputs.
    pub struct SweepRegion,
    caps = SweepRegionCaps,
    kind = RegionKind::Sweep,
    restrict_fn = restrict_sweep
);

define_cx_region!(
    /// Scoped cell writer region (`0,0,0,1,0`): store handles scoped by cell and
    /// lane; time evidence arrives in the request.
    pub struct CellWriterRegion,
    caps = CellWriterRegionCaps,
    kind = RegionKind::CellWriter,
    restrict_fn = restrict_cell_writer
);

define_cx_region!(
    /// Scoped object store region (`0,0,0,1,0`): content-addressed object staging
    /// and publication handles only.
    pub struct ObjectStoreRegion,
    caps = ObjectStoreRegionCaps,
    kind = RegionKind::ObjectStore,
    restrict_fn = restrict_object_store
);

define_cx_region!(
    /// Derived projection region (`1,0,0,1,0`): reads a pinned committed prefix
    /// and writes only authorized derived views.
    pub struct ProjectionRegion,
    caps = ProjectionRegionCaps,
    kind = RegionKind::Projection,
    restrict_fn = restrict_projection
);

define_cx_region!(
    /// Optional Waybill fetch region (`1,1,0,1,0`): source allow-list staging
    /// bytes and fetch receipts.
    pub struct FetchRegion,
    caps = FetchRegionCaps,
    kind = RegionKind::Fetch,
    restrict_fn = restrict_fetch
);

define_cx_region!(
    /// Finance bridge region (`1,1,0,1,0`): local subprocess accounting lane;
    /// training has no route here.
    pub struct FinanceBridgeRegion,
    caps = FinanceBridgeRegionCaps,
    kind = RegionKind::FinanceBridge,
    restrict_fn = restrict_finance_bridge
);

impl CellWriterRegion {
    /// Bind a cell scope alongside this writer region (cell handles never enter
    /// `SessionRegion`).
    pub fn scoped_cell(&self, cell: CellId) -> ScopedCellHandle<'_> {
        ScopedCellHandle { region: self, cell }
    }
}

/// Writer-scoped cell handle carrying a live reference to [`CellWriterRegion`]
/// so native store I/O always verifies the writer ceiling first.
pub struct ScopedCellHandle<'a> {
    region: &'a CellWriterRegion,
    cell: CellId,
}

impl ScopedCellHandle<'_> {
    pub const fn cell(&self) -> CellId {
        self.cell
    }

    pub fn verify_io(&self, child_actual_mask: RegionCeiling) -> Result<(), RegionCapError> {
        self.region.verify_native_io(child_actual_mask)
    }
}

// ------------------------------------------------------------ WorldCompute (effect-free, zero Cx)

/// Effect-free world compute scope (`0,0,0,0,0`): holds no `asupersync::Cx` and
/// exposes only pure integer/immutable state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldCompute {
    world_id: u64,
    ceiling: RegionCeiling,
}

impl WorldCompute {
    pub const KIND: RegionKind = RegionKind::World;

    pub fn new(world_id: u64) -> Self {
        Self {
            world_id,
            ceiling: Self::KIND.ceiling(),
        }
    }

    pub const fn world_id(&self) -> u64 {
        self.world_id
    }

    pub const fn ceiling(&self) -> RegionCeiling {
        self.ceiling
    }
}

/// Pure immutable inputs for one admitted world compute slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldSliceInput {
    pub world_id: u64,
    pub max_steps: u64,
    pub seed: u64,
}

/// Deterministic outcome of one pure world compute slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldSliceResult {
    pub world_id: u64,
    pub steps_executed: u64,
    pub cancelled: bool,
    pub accumulator: u64,
}

/// Pure caller-driven world slice runner. Deliberately accepts NO `Cx` (mining
/// rule R-2, §33.4, BD-0043.1 Case 5): cancellation is polled via `&mut dyn FnMut() -> bool`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldRunner {
    scope: WorldCompute,
}

impl WorldRunner {
    pub const fn new(scope: WorldCompute) -> Self {
        Self { scope }
    }

    pub const fn scope(&self) -> WorldCompute {
        self.scope
    }

    pub fn run_slice(
        &self,
        input: WorldSliceInput,
        is_cancelled: &mut dyn FnMut() -> bool,
    ) -> WorldSliceResult {
        let mut steps_executed = 0u64;
        let mut accumulator = input.seed.wrapping_add(self.scope.world_id);
        let mut cancelled = false;
        while steps_executed < input.max_steps {
            if is_cancelled() {
                cancelled = true;
                break;
            }
            accumulator = accumulator
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407 ^ steps_executed);
            steps_executed += 1;
        }
        WorldSliceResult {
            world_id: input.world_id,
            steps_executed,
            cancelled,
            accumulator,
        }
    }
}

// ------------------------------------------------------------ EvalCap (unforgeable, !Send, !Serialize)

/// Channel / role requesting an evaluation capability handle (§33.4, PO-GYM-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SessionChannelKind {
    Evaluator,
    Actor,
    Trainer,
    EmbeddedPython,
}

/// Compartment identifier binding an evaluation grant to one isolated arena compartment.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CompartmentId(String);

impl CompartmentId {
    pub fn new(id: impl Into<String>) -> Result<Self, &'static str> {
        let s = id.into();
        if s.trim().is_empty() {
            return Err("compartment id must be non-empty");
        }
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Bootstrap grant verified by [`SessionRegion::mint_eval_cap`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatorBootstrapGrant {
    pub principal: PrincipalId,
    pub compartment: CompartmentId,
    pub channel: SessionChannelKind,
    pub evaluator_authorized: bool,
}

/// Failure when minting [`EvalCap`] (maps to `RC-603` per PO-GYM-5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalCapError {
    pub code: RefusalCode,
    pub reason: &'static str,
}

impl fmt::Display for EvalCapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RC-{}: {}", self.code.raw(), self.reason)
    }
}

impl std::error::Error for EvalCapError {}

/// Unforgeable, non-`Send`, non-`Sync`, non-serializable evaluation capability
/// minted exclusively inside an evaluator-authorized [`SessionRegion`] (§33.4,
/// BD-0043.1, PO-GYM-5). Cannot enter [`WorldCompute`] or cross thread/socket
/// boundaries.
#[derive(Debug)]
pub struct EvalCap {
    principal: PrincipalId,
    compartment: CompartmentId,
    _local_only: PhantomData<Rc<()>>,
}

impl EvalCap {
    pub fn principal(&self) -> &PrincipalId {
        &self.principal
    }

    pub fn compartment(&self) -> &CompartmentId {
        &self.compartment
    }
}

impl SessionRegion {
    /// Mint an [`EvalCap`] only when `grant` names an authorized evaluator
    /// principal on an evaluator channel for `expected_compartment`. Any actor,
    /// trainer, or embedded Python caller is refused with `RC-603`.
    pub fn mint_eval_cap(
        &self,
        grant: &EvaluatorBootstrapGrant,
        expected_compartment: &CompartmentId,
    ) -> Result<EvalCap, EvalCapError> {
        let rc603 = RefusalCode::from_registered(603)
            .expect("RC-603 must remain registered in registries/refusals.toml");

        if grant.channel != SessionChannelKind::Evaluator || !grant.evaluator_authorized {
            return Err(EvalCapError {
                code: rc603,
                reason: "EvalCap requires an authorized evaluator session channel (PO-GYM-5)",
            });
        }
        if &grant.compartment != expected_compartment {
            return Err(EvalCapError {
                code: rc603,
                reason: "EvalCap bootstrap grant compartment mismatch",
            });
        }
        Ok(EvalCap {
            principal: grant.principal,
            compartment: grant.compartment.clone(),
            _local_only: PhantomData,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_nine_region_kinds_have_remote_off() {
        for kind in RegionKind::ALL {
            assert!(
                !kind.ceiling().remote,
                "{} must keep REMOTE = 0",
                kind.name()
            );
        }
    }
}
