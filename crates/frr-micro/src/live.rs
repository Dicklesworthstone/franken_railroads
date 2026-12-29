//! T2a-live (BD-0264.2). Positions on the wire are mm. Internally use
//! metres, seconds, kg, N and 32 fractional bits. A billion metres fits
//! without trying to store a continental run as Q32.32 millimetres.
//!
//! The only time loop is in this crate. Call [advance] at a realized
//! event, then commit the returned train together with the event. Keep
//! the previous value if any validation or scheduling operation fails.
//! [fixed_trial] exposes pre-admission observations to PO-MICRO-5 without
//! manufacturing a qualified live class.

mod account;
mod authority;
mod driver;
mod fixed;
mod motion;
mod profile;
mod qualification;

use crate::{energy::BalanceReport, tpc};
use frr_core::{Blake3, key::EntityKey, time::Tick};
use std::sync::Arc;

pub use account::Fuel;
pub use authority::{AuthorityStep, AuthorityTimeline};
pub use fixed::Q32_32;
pub use profile::Profile;
pub use qualification::{Comparison, Differential, LiveIdentity, PoMicro5};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fault {
    Input(tpc::Error),
    Overflow,
    DivisionByZero,
    Geometry,
    Curvature,
    BrakeCurve,
    BrakeCapacity,
    Overspeed,
    LateBrake,
    Stalled,
    Authority,
    History,
    Time,
    Resolution,
    Fuel,
}

impl From<tpc::Error> for Fault {
    fn from(e: tpc::Error) -> Self {
        Self::Input(e)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct State {
    pub pos_mm: i64,
    /// Metres per second.
    pub v: Q32_32,
    /// Commanded notch. Duty and idle durations are metered separately.
    pub notch: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mark {
    Grant,
    Limit(Q32_32),
    TailClear,
    StopComplete,
    HeadAtTimingPoint,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Milestone {
    pub at: Tick,
    pub kind: Mark,
    pub state: State,
}

#[derive(Clone, Debug)]
pub struct LiveTrain {
    profile: Arc<Profile>,
    identity: LiveIdentity,
    at: Tick,
    position: Q32_32,
    v: Q32_32,
    limit: Option<Q32_32>,
    brake: Option<motion::Brake>,
    started: bool,
    consumed: usize,
    history: Blake3,
    account: account::Account,
    finished: bool,
}

impl LiveTrain {
    /// The optional pair is the reviewed manifest pin and the evidence
    /// it names. Absence, mismatch or failure selects the D2 integrator.
    pub fn new(
        profile: Profile,
        at: Tick,
        reviewed: Option<(Blake3, &PoMicro5)>,
    ) -> Result<Self, Fault> {
        let identity = LiveIdentity::select(&profile, reviewed);
        Ok(Self {
            identity,
            at,
            position: profile::metres(profile.entry.pos_mm)?,
            v: profile.entry.v,
            limit: None,
            brake: None,
            started: false,
            profile: Arc::new(profile),
            consumed: 0,
            history: AuthorityTimeline::default().prefix(0)?,
            account: account::Account::default(),
            finished: false,
        })
    }
    pub fn at(&self) -> Tick {
        self.at
    }
    pub fn entity(&self) -> EntityKey {
        self.profile.train
    }
    pub fn identity(&self) -> LiveIdentity {
        self.identity
    }
    pub fn state(&self) -> State {
        State {
            // The Q range in mm is strictly smaller than i64.
            pos_mm: self.position.milli().expect("Q metres fit i64 millimetres"),
            v: self.v,
            notch: self.profile.entry.notch,
        }
    }
    pub fn energy(&self) -> BalanceReport {
        self.account.energy(&self.profile, self.v)
    }
    pub fn fuel(&self) -> Result<Fuel, Fault> {
        self.account.fuel(&self.profile)
    }
    pub fn finished(&self) -> bool {
        self.finished
    }

    /// Lossless continuation commitment. Include unrounded position and
    /// the realized authority prefix, even when the displayed mm coincide.
    pub fn canonical(&self) -> Vec<u8> {
        let mut bytes = b"frr.micro.live.train.v2\0".to_vec();
        bytes.extend(self.identity.digest().as_bytes());
        bytes.extend(self.at.get().to_le_bytes());
        bytes.extend(self.position.bits().to_le_bytes());
        bytes.extend(self.v.bits().to_le_bytes());
        bytes.extend(self.limit.unwrap_or(Q32_32::ZERO).bits().to_le_bytes());
        bytes.push(u8::from(self.brake.is_some()));
        if let Some(brake) = self.brake {
            for n in [brake.end, brake.exit, brake.left] {
                bytes.extend(n.bits().to_le_bytes());
            }
        }
        bytes.push(u8::from(self.started));
        bytes.extend((self.consumed as u64).to_le_bytes());
        bytes.extend(self.history.as_bytes());
        self.account.encode(&mut bytes);
        bytes.push(u8::from(self.finished));
        bytes
    }
}

pub type Advance = frr_core::live::Advance<LiveTrain>;

impl frr_core::live::LiveMotion for LiveTrain {
    type Authority = AuthorityTimeline;
    type Milestone = Milestone;
    type Fault = Fault;

    fn entity(&self) -> EntityKey {
        self.entity()
    }
    fn at(&self) -> Tick {
        self.at()
    }
    fn binding(&self) -> (Blake3, frr_core::quantity::Determinism) {
        (self.identity.digest(), self.identity.determinism())
    }
    fn canonical(&self) -> Vec<u8> {
        self.canonical()
    }
    fn latest_order(authority: &AuthorityTimeline) -> Option<Tick> {
        authority.events.iter().map(|(at, _)| *at).max()
    }
    fn advance(
        &self,
        from: Tick,
        to: Tick,
        authority: &AuthorityTimeline,
    ) -> Result<Advance, Fault> {
        advance(self, from, to, authority)
    }
}

pub fn advance(
    train: &LiveTrain,
    from: Tick,
    to: Tick,
    authority: &AuthorityTimeline,
) -> Result<Advance, Fault> {
    if train.identity.receipt().is_some() {
        driver::run::<Q32_32>(train, from, to, authority)
    } else {
        driver::run::<f64>(train, from, to, authority)
    }
}

#[derive(Clone, Debug)]
pub struct Trial {
    pub state: State,
    pub milestones: Vec<Milestone>,
    pub canonical: Vec<u8>,
    pub balance: BalanceReport,
    pub fuel: Fuel,
}

/// A comparison output, deliberately not a continuation for [advance].
pub fn fixed_trial(
    profile: Profile,
    from: Tick,
    to: Tick,
    authority: &AuthorityTimeline,
) -> Result<Trial, Fault> {
    let initial = LiveTrain::new(profile, from, None)?;
    let Advance { train, milestones } = driver::run::<Q32_32>(&initial, from, to, authority)?;
    let mut canonical = b"frr.micro.live.trial.v1\0".to_vec();
    canonical.extend(train.canonical());
    for mark in &milestones {
        canonical.extend(mark.at.get().to_le_bytes());
        match mark.kind {
            Mark::Grant => canonical.push(0),
            Mark::Limit(cap) => {
                canonical.push(1);
                canonical.extend(cap.bits().to_le_bytes());
            }
            Mark::TailClear => canonical.push(2),
            Mark::StopComplete => canonical.push(3),
            Mark::HeadAtTimingPoint => canonical.push(4),
        }
        canonical.extend(mark.state.pos_mm.to_le_bytes());
        canonical.extend(mark.state.v.bits().to_le_bytes());
        canonical.push(mark.state.notch);
    }
    Ok(Trial {
        state: train.state(),
        milestones,
        canonical,
        balance: train.energy(),
        fuel: train.fuel()?,
    })
}

/// Standalone physical step of at most one second. For successive
/// intervals use [advance] so sub-millimetre distance is retained.
pub struct Inputs<'a> {
    pub profile: &'a Profile,
    pub authority: &'a AuthorityTimeline,
    pub from: Tick,
}

pub fn step(state: State, dt: Tick, inputs: &Inputs<'_>) -> Result<State, Fault> {
    if !(1..=1000).contains(&dt.get()) {
        return Err(Fault::Time);
    }
    let p = inputs.profile;
    if state.notch != p.entry.notch || !(p.entry.pos_mm..p.target_mm).contains(&state.pos_mm) {
        return Err(Fault::Geometry);
    }
    let mut train = LiveTrain::new(p.clone(), inputs.from, None)?;
    train.position = profile::metres(state.pos_mm)?;
    train.v = state.v;
    let to = Tick::new(inputs.from.get().checked_add(dt.get()).ok_or(Fault::Time)?);
    Ok(
        driver::run::<Q32_32>(&train, inputs.from, to, inputs.authority)?
            .train
            .state(),
    )
}
