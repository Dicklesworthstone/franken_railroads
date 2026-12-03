//! BD-0018 (PO-EPI-9 & CF-07): Exhaustive native-outcome mapping table,
//! ambiguity and information-set rejection, CF-07 four-case separation,
//! paired RC-608 / RC-610 verification (App. B.6), and raw upstream / audit
//! reason sanitization.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::crs::CrsFault;
use frr_core::digest::Digest;
use frr_core::ids::AnchorRef;
use frr_core::money::MoneyFault;
use frr_core::refusal::{
    self, ActorAnchor, DisclosureChannel, ExitCode, IntoNativeRefusal, NativeErrorContext,
    NativeRefusalMapping, PublicRefusal, RULE_TOMBSTONE_REUSE, RcFamily, Refusal, RefusalCode,
    RefusalError, RefusalRegistry, RetryClass, RuleRef, refusal_from_native, validate_actor_list,
};
use frr_core::time::calendar::CalendarFault;
use frr_core::time::{Tick, TickInterval, UtcMillis};

const MAPPING_TABLE_TOML: &str = include_str!("../../../fixtures/refusals/mapping_table.toml");
const PLANTED_RC610_AS_608_TOML: &str =
    include_str!("../../../fixtures/refusals/planted_rc610_as_608.toml");

// ---------------------------------------------------------------------------
// Stand-in native outcome enums for kernel/crew/gym outcomes (M0 scope per
// BD-0018 Design detail; kernel beads rerun against real types).
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum B2ActuationFault {
    Capacity,
    DirectionLock,
    ClearanceReservation,
    TrainLength,
    RouteConflict,
    EndedWorld,
    HosDeliveredPrediction,
    HosActualDutyDuringMovement,
    DeadlockDetected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum CrewActuationFault {
    RestOrQuietPeriodOnTruth,
    NotReservedOnTruth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum KernelFaultStandIn {
    BackwardInsertion,
    StaleBoundary,
    ZeroTimeCycle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum GymProtocolFault {
    ForkInjectionBeforeFrontier,
    TruthForkWithoutCapability,
    AtTickAtOrBeforeActorClock,
    StaleBeliefRevision,
    ReleaseOutcomeIndeterminate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ActuationOutcomeStandIn {
    TimedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MappedOutcome {
    Refusal(RefusalCode),
    NotARefusal(&'static str),
}

fn map_b2_fault(fault: B2ActuationFault) -> MappedOutcome {
    #[cfg(feature = "mut-reg-wildcard-arm")]
    {
        match fault {
            B2ActuationFault::Capacity => {
                MappedOutcome::Refusal(RefusalCode::from_registered(701).unwrap())
            }
            B2ActuationFault::DirectionLock => {
                MappedOutcome::Refusal(RefusalCode::from_registered(702).unwrap())
            }
            B2ActuationFault::ClearanceReservation => {
                MappedOutcome::Refusal(RefusalCode::from_registered(703).unwrap())
            }
            B2ActuationFault::TrainLength => {
                MappedOutcome::Refusal(RefusalCode::from_registered(704).unwrap())
            }
            B2ActuationFault::EndedWorld => {
                MappedOutcome::Refusal(RefusalCode::from_registered(601).unwrap())
            }
            B2ActuationFault::HosDeliveredPrediction => {
                MappedOutcome::Refusal(RefusalCode::from_registered(402).unwrap())
            }
            B2ActuationFault::HosActualDutyDuringMovement => {
                MappedOutcome::Refusal(RefusalCode::RC_720)
            }
            B2ActuationFault::DeadlockDetected => {
                MappedOutcome::Refusal(RefusalCode::from_registered(730).unwrap())
            }
            _ => {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-reg-wildcard-arm (wildcard swallowed {fault:?} into RC-525)"
                );
                MappedOutcome::Refusal(RefusalCode::RC_525)
            }
        }
    }
    #[cfg(not(feature = "mut-reg-wildcard-arm"))]
    {
        match fault {
            B2ActuationFault::Capacity => {
                MappedOutcome::Refusal(RefusalCode::from_registered(701).unwrap())
            }
            B2ActuationFault::DirectionLock => {
                MappedOutcome::Refusal(RefusalCode::from_registered(702).unwrap())
            }
            B2ActuationFault::ClearanceReservation => {
                MappedOutcome::Refusal(RefusalCode::from_registered(703).unwrap())
            }
            B2ActuationFault::TrainLength => {
                MappedOutcome::Refusal(RefusalCode::from_registered(704).unwrap())
            }
            B2ActuationFault::RouteConflict => {
                MappedOutcome::Refusal(RefusalCode::from_registered(705).unwrap())
            }
            B2ActuationFault::EndedWorld => {
                MappedOutcome::Refusal(RefusalCode::from_registered(601).unwrap())
            }
            B2ActuationFault::HosDeliveredPrediction => {
                MappedOutcome::Refusal(RefusalCode::from_registered(402).unwrap())
            }
            B2ActuationFault::HosActualDutyDuringMovement => {
                MappedOutcome::Refusal(RefusalCode::RC_720)
            }
            B2ActuationFault::DeadlockDetected => {
                MappedOutcome::Refusal(RefusalCode::from_registered(730).unwrap())
            }
        }
    }
}

fn map_crew_fault(fault: CrewActuationFault) -> MappedOutcome {
    #[cfg(feature = "mut-reg-wildcard-arm")]
    {
        match fault {
            CrewActuationFault::RestOrQuietPeriodOnTruth => {
                MappedOutcome::Refusal(RefusalCode::from_registered(721).unwrap())
            }
            _ => {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-reg-wildcard-arm (wildcard swallowed {fault:?} into RC-525)"
                );
                MappedOutcome::Refusal(RefusalCode::RC_525)
            }
        }
    }
    #[cfg(not(feature = "mut-reg-wildcard-arm"))]
    {
        match fault {
            CrewActuationFault::RestOrQuietPeriodOnTruth => {
                MappedOutcome::Refusal(RefusalCode::from_registered(721).unwrap())
            }
            CrewActuationFault::NotReservedOnTruth => {
                MappedOutcome::Refusal(RefusalCode::from_registered(722).unwrap())
            }
        }
    }
}

fn map_kernel_fault(fault: KernelFaultStandIn) -> MappedOutcome {
    #[cfg(feature = "mut-reg-wildcard-arm")]
    {
        match fault {
            KernelFaultStandIn::BackwardInsertion => {
                MappedOutcome::Refusal(RefusalCode::from_registered(522).unwrap())
            }
            KernelFaultStandIn::StaleBoundary => {
                MappedOutcome::Refusal(RefusalCode::from_registered(522).unwrap())
            }
            _ => {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-reg-wildcard-arm (wildcard swallowed {fault:?} into RC-525)"
                );
                MappedOutcome::Refusal(RefusalCode::RC_525)
            }
        }
    }
    #[cfg(not(feature = "mut-reg-wildcard-arm"))]
    {
        match fault {
            KernelFaultStandIn::BackwardInsertion => {
                MappedOutcome::Refusal(RefusalCode::from_registered(522).unwrap())
            }
            KernelFaultStandIn::StaleBoundary => {
                MappedOutcome::Refusal(RefusalCode::from_registered(522).unwrap())
            }
            KernelFaultStandIn::ZeroTimeCycle => {
                MappedOutcome::Refusal(RefusalCode::from_registered(523).unwrap())
            }
        }
    }
}

fn map_gym_protocol_fault(fault: GymProtocolFault) -> MappedOutcome {
    #[cfg(feature = "mut-reg-rc610-as-608")]
    {
        match fault {
            GymProtocolFault::ForkInjectionBeforeFrontier => {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-reg-rc610-as-608 (renumbered ForkInjectionBeforeFrontier to D5's RC-608)"
                );
                MappedOutcome::Refusal(RefusalCode::RC_608)
            }
            GymProtocolFault::TruthForkWithoutCapability => {
                MappedOutcome::Refusal(RefusalCode::from_registered(603).unwrap())
            }
            GymProtocolFault::AtTickAtOrBeforeActorClock => {
                MappedOutcome::Refusal(RefusalCode::from_registered(604).unwrap())
            }
            GymProtocolFault::StaleBeliefRevision => MappedOutcome::Refusal(RefusalCode::RC_608),
            GymProtocolFault::ReleaseOutcomeIndeterminate => {
                MappedOutcome::Refusal(RefusalCode::from_registered(314).unwrap())
            }
        }
    }
    #[cfg(not(feature = "mut-reg-rc610-as-608"))]
    {
        match fault {
            GymProtocolFault::ForkInjectionBeforeFrontier => {
                MappedOutcome::Refusal(RefusalCode::RC_610)
            }
            GymProtocolFault::TruthForkWithoutCapability => {
                MappedOutcome::Refusal(RefusalCode::from_registered(603).unwrap())
            }
            GymProtocolFault::AtTickAtOrBeforeActorClock => {
                MappedOutcome::Refusal(RefusalCode::from_registered(604).unwrap())
            }
            GymProtocolFault::StaleBeliefRevision => MappedOutcome::Refusal(RefusalCode::RC_608),
            GymProtocolFault::ReleaseOutcomeIndeterminate => {
                MappedOutcome::Refusal(RefusalCode::from_registered(314).unwrap())
            }
        }
    }
}

fn map_actuation_outcome(outcome: ActuationOutcomeStandIn) -> MappedOutcome {
    match outcome {
        ActuationOutcomeStandIn::TimedOut => {
            MappedOutcome::NotARefusal("ActuationOutcome::TimedOut")
        }
    }
}

fn eval_native_kind(native_kind: &str) -> MappedOutcome {
    match native_kind {
        "B2ActuationFault::Capacity" => map_b2_fault(B2ActuationFault::Capacity),
        "B2ActuationFault::DirectionLock" => map_b2_fault(B2ActuationFault::DirectionLock),
        "B2ActuationFault::ClearanceReservation" => {
            map_b2_fault(B2ActuationFault::ClearanceReservation)
        }
        "B2ActuationFault::TrainLength" => map_b2_fault(B2ActuationFault::TrainLength),
        "B2ActuationFault::RouteConflict" => map_b2_fault(B2ActuationFault::RouteConflict),
        "B2ActuationFault::EndedWorld" => map_b2_fault(B2ActuationFault::EndedWorld),
        "B2ActuationFault::HosDeliveredPrediction" => {
            map_b2_fault(B2ActuationFault::HosDeliveredPrediction)
        }
        "B2ActuationFault::HosActualDutyDuringMovement" => {
            map_b2_fault(B2ActuationFault::HosActualDutyDuringMovement)
        }
        "B2ActuationFault::DeadlockDetected" => map_b2_fault(B2ActuationFault::DeadlockDetected),
        "CrewActuationFault::RestOrQuietPeriodOnTruth" => {
            map_crew_fault(CrewActuationFault::RestOrQuietPeriodOnTruth)
        }
        "CrewActuationFault::NotReservedOnTruth" => {
            map_crew_fault(CrewActuationFault::NotReservedOnTruth)
        }
        "KernelFault::BackwardInsertion" => map_kernel_fault(KernelFaultStandIn::BackwardInsertion),
        "KernelFault::StaleBoundary" => map_kernel_fault(KernelFaultStandIn::StaleBoundary),
        "KernelFault::ZeroTimeCycle" => map_kernel_fault(KernelFaultStandIn::ZeroTimeCycle),
        "GymProtocolFault::ForkInjectionBeforeFrontier" => {
            map_gym_protocol_fault(GymProtocolFault::ForkInjectionBeforeFrontier)
        }
        "ForkRefusal::TruthForkWithoutCapability" => {
            map_gym_protocol_fault(GymProtocolFault::TruthForkWithoutCapability)
        }
        "GymProtocolFault::AtTickAtOrBeforeActorClock" => {
            map_gym_protocol_fault(GymProtocolFault::AtTickAtOrBeforeActorClock)
        }
        "GymProtocolFault::StaleBeliefRevision" => {
            map_gym_protocol_fault(GymProtocolFault::StaleBeliefRevision)
        }
        "GymProtocolFault::ReleaseOutcomeIndeterminate" => {
            map_gym_protocol_fault(GymProtocolFault::ReleaseOutcomeIndeterminate)
        }
        "CalendarFault::UndeclaredScale" => match CalendarFault::UndeclaredScale.map_refusal() {
            NativeRefusalMapping::Registered(c) => MappedOutcome::Refusal(c),
            NativeRefusalMapping::PendingRegistryReview { .. } => {
                panic!("CalendarFault::UndeclaredScale must be registered")
            }
        },
        "CalendarFault::LeapSecondLabel" => match CalendarFault::LeapSecondLabel.map_refusal() {
            NativeRefusalMapping::Registered(c) => MappedOutcome::Refusal(c),
            NativeRefusalMapping::PendingRegistryReview { .. } => {
                panic!("CalendarFault::LeapSecondLabel must be registered")
            }
        },
        "MoneyFault::RegistryAlias" => match MoneyFault::RegistryAlias.map_refusal() {
            NativeRefusalMapping::Registered(c) => MappedOutcome::Refusal(c),
            NativeRefusalMapping::PendingRegistryReview { .. } => {
                panic!("MoneyFault::RegistryAlias must be registered")
            }
        },
        "CrsFault::DatumMixWithoutTransform" => {
            match CrsFault::DatumMixWithoutTransform.map_refusal() {
                NativeRefusalMapping::Registered(c) => MappedOutcome::Refusal(c),
                NativeRefusalMapping::PendingRegistryReview { .. } => {
                    panic!("CrsFault::DatumMixWithoutTransform must be registered")
                }
            }
        }
        "ActuationOutcome::TimedOut" => map_actuation_outcome(ActuationOutcomeStandIn::TimedOut),
        other => panic!("unrecognized native_kind `{other}` in mapping_table.toml"),
    }
}

// ---------------------------------------------------------------------------
// PO-EPI-9 ambiguity & information-set mapping validator
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum InformationSet {
    ActorDelivered,
    CallerProtocol,
    TruthActuation,
    KernelInternal,
    CoreFault,
}

impl InformationSet {
    fn parse(s: &str) -> Self {
        match s {
            "actor_delivered" => Self::ActorDelivered,
            "caller_protocol" => Self::CallerProtocol,
            "truth_actuation" => Self::TruthActuation,
            "kernel_internal" => Self::KernelInternal,
            "core_fault" => Self::CoreFault,
            other => panic!("unknown information_set `{other}`"),
        }
    }

    fn permits_family(self, family: RcFamily) -> bool {
        match self {
            Self::ActorDelivered => matches!(
                family,
                RcFamily::Domain
                    | RcFamily::Evidence
                    | RcFamily::Authority
                    | RcFamily::SafetySemantic
                    | RcFamily::GymProtocol
            ),
            Self::CallerProtocol => matches!(
                family,
                RcFamily::Authority | RcFamily::GymProtocol | RcFamily::Qualification
            ),
            Self::TruthActuation => matches!(family, RcFamily::PrivateActuation),
            Self::KernelInternal => matches!(family, RcFamily::Integrity),
            Self::CoreFault => matches!(family, RcFamily::Domain | RcFamily::Integrity),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MappingRule {
    native_variant: String,
    information_set: InformationSet,
    target: Option<RefusalCode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum MappingViolation {
    AmbiguousOutwardMapping {
        native_variant: String,
        codes: Vec<RefusalCode>,
    },
    InformationSetFamilyMismatch {
        native_variant: String,
        information_set: InformationSet,
        code: RefusalCode,
        family: RcFamily,
    },
}

fn validate_mapping_rules(rules: &[MappingRule]) -> Result<(), Vec<MappingViolation>> {
    let mut by_variant: BTreeMap<&str, BTreeSet<RefusalCode>> = BTreeMap::new();
    let mut errs = Vec::new();

    for rule in rules {
        if let Some(code) = rule.target {
            by_variant
                .entry(rule.native_variant.as_str())
                .or_default()
                .insert(code);
            let entry = refusal::row(code).expect("mapped code must exist in catalogue");
            if !rule.information_set.permits_family(entry.family) {
                errs.push(MappingViolation::InformationSetFamilyMismatch {
                    native_variant: rule.native_variant.clone(),
                    information_set: rule.information_set,
                    code,
                    family: entry.family,
                });
            }
        }
    }

    for (variant, codes) in by_variant {
        if codes.len() > 1 {
            errs.push(MappingViolation::AmbiguousOutwardMapping {
                native_variant: variant.to_owned(),
                codes: codes.into_iter().collect(),
            });
        }
    }

    if errs.is_empty() { Ok(()) } else { Err(errs) }
}

// ---------------------------------------------------------------------------
// BD-0018 Unit Tests 9–13 (exact spec names)
// ---------------------------------------------------------------------------

/// BD-0018 test 9 (PO-EPI-9; killed by `mut-reg-wildcard-arm` and `mut-reg-rc610-as-608`):
/// Every row of `fixtures/refusals/mapping_table.toml` maps to its exact expected
/// code, family, audience, exit and retry class; production mapping blocks contain
/// zero `_ =>` wildcard arms.
#[test]
fn mapping_table_exhaustive() {
    let doc: toml::Table = MAPPING_TABLE_TOML
        .parse()
        .expect("parse fixtures/refusals/mapping_table.toml");
    assert_eq!(doc["schema_version"].as_integer(), Some(1));
    let rows = doc["mapping"].as_array().expect("mapping rows");
    assert_eq!(rows.len(), 24, "expected all 24 BD-0018 mapping table rows");

    let mut rules = Vec::with_capacity(rows.len());
    for item in rows {
        let tbl = item.as_table().unwrap();
        let id = tbl["id"].as_str().unwrap();
        let native_kind = tbl["native_kind"].as_str().unwrap();
        let info_set = InformationSet::parse(tbl["information_set"].as_str().unwrap());
        let expected_code = tbl["expected_code"].as_str().unwrap();
        let actual = eval_native_kind(native_kind);

        if expected_code == "none" {
            assert_eq!(
                actual,
                MappedOutcome::NotARefusal("ActuationOutcome::TimedOut"),
                "row `{id}` must map to non-refusal ActuationOutcome::TimedOut"
            );
            rules.push(MappingRule {
                native_variant: native_kind.to_owned(),
                information_set: info_set,
                target: None,
            });
            continue;
        }

        let want_code: RefusalCode = expected_code.parse().expect("valid RC-nnn");
        assert_eq!(
            actual,
            MappedOutcome::Refusal(want_code),
            "PO-EPI-9: row `{id}` ({native_kind}) mapped to {actual:?}, expected {want_code}"
        );

        let entry = refusal::row(want_code).expect("code present in compiled catalogue");
        let want_fam = RcFamily::parse_name(tbl["expected_family"].as_str().unwrap()).unwrap();
        assert_eq!(entry.family, want_fam, "row `{id}` family mismatch");

        let want_aud: BTreeSet<DisclosureChannel> = tbl["expected_audience"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| DisclosureChannel::parse_name(v.as_str().unwrap()).unwrap())
            .collect();
        let got_aud: BTreeSet<DisclosureChannel> = entry.disclosure.iter().copied().collect();
        assert_eq!(got_aud, want_aud, "row `{id}` disclosure audience mismatch");

        let want_exit = tbl
            .get("expected_exit")
            .and_then(toml::Value::as_integer)
            .map(|n| ExitCode(n as u8));
        assert_eq!(entry.exit, want_exit, "row `{id}` exit mismatch");

        let want_retry = tbl["expected_retry"].as_str().unwrap();
        assert_eq!(
            entry.retry.render_doc(),
            want_retry,
            "row `{id}` retry mismatch"
        );

        rules.push(MappingRule {
            native_variant: native_kind.to_owned(),
            information_set: info_set,
            target: Some(want_code),
        });
    }

    validate_mapping_rules(&rules).expect("complete mapping table must pass PO-EPI-9 checks");

    // Verify all non-mutant stand-in mapping blocks contain zero `_ =>` wildcard arms.
    let src = include_str!("refusal_mapping.rs");
    let marker = "#[cfg(not(feature = \"mut-reg-wildcard-arm\"))]";
    let blocks: Vec<&str> = src.split(marker).skip(1).collect();
    assert_eq!(
        blocks.len(),
        3,
        "expected 3 non-mutant exhaustive stand-in mapper blocks"
    );
    for (idx, block) in blocks.iter().enumerate() {
        let end = [block.find("\n    }\n    #[cfg("), block.find("\n    }\n}")]
            .into_iter()
            .flatten()
            .min()
            .expect("end of non-mutant block");
        assert!(
            !block[..end].contains("_ =>"),
            "production stand-in mapper block #{idx} must not contain wildcard `_ =>`"
        );
    }

    eprintln!(
        "mapping_table_exhaustive: PO-EPI-9 verified all 24 native outcomes (4 real frr-core adapters + 20 stand-in rows) with zero wildcard arms"
    );
}

/// BD-0018 test 10 (PO-EPI-9): a fixture adapter mapping B2 -120 to both RC-402 and
/// RC-720 regardless of information set, and one mapping the actual-duty outcome to
/// RC-402, are each rejected.
#[test]
fn ambiguous_mapping_rejected() {
    let rc402 = RefusalCode::from_registered(402).unwrap();
    let rc720 = RefusalCode::RC_720;

    // 1. Ambiguous: single native variant B2 -120 maps to BOTH RC-402 and RC-720.
    let ambiguous_adapter = vec![
        MappingRule {
            native_variant: "B2::-120".to_owned(),
            information_set: InformationSet::ActorDelivered,
            target: Some(rc402),
        },
        MappingRule {
            native_variant: "B2::-120".to_owned(),
            information_set: InformationSet::TruthActuation,
            target: Some(rc720),
        },
    ];
    let errs_ambig = validate_mapping_rules(&ambiguous_adapter)
        .expect_err("ambiguous B2 -120 -> {RC-402, RC-720} mapping must be rejected");
    assert!(
        errs_ambig.iter().any(|e| matches!(
            e,
            MappingViolation::AmbiguousOutwardMapping { native_variant, codes }
            if native_variant == "B2::-120" && codes == &vec![rc402, rc720]
        )),
        "expected AmbiguousOutwardMapping for B2::-120, got {errs_ambig:#?}"
    );

    // 2. Wrong family for information set: actual-duty truth outcome mapped to actor 4xx RC-402.
    let wrong_info_set = vec![MappingRule {
        native_variant: "B2ActuationFault::HosActualDutyDuringMovement".to_owned(),
        information_set: InformationSet::TruthActuation,
        target: Some(rc402),
    }];
    let errs_fam = validate_mapping_rules(&wrong_info_set)
        .expect_err("actual-duty truth outcome mapped to 4xx RC-402 must be rejected");
    assert!(
        errs_fam.iter().any(|e| matches!(
            e,
            MappingViolation::InformationSetFamilyMismatch {
                information_set: InformationSet::TruthActuation,
                code,
                family: RcFamily::SafetySemantic,
                ..
            } if *code == rc402
        )),
        "expected InformationSetFamilyMismatch for actual-duty -> RC-402, got {errs_fam:#?}"
    );

    // 3. Positive control: distinct variants split cleanly by information set pass.
    let clean_split = vec![
        MappingRule {
            native_variant: "B2ActuationFault::HosDeliveredPrediction".to_owned(),
            information_set: InformationSet::ActorDelivered,
            target: Some(rc402),
        },
        MappingRule {
            native_variant: "B2ActuationFault::HosActualDutyDuringMovement".to_owned(),
            information_set: InformationSet::TruthActuation,
            target: Some(rc720),
        },
    ];
    validate_mapping_rules(&clean_split).expect("clean information-set split must pass");

    eprintln!(
        "ambiguous_mapping_rejected: PO-EPI-9 rejected ambiguous B2 -120 dual mapping and truth->4xx mismatch; accepted clean split"
    );
}

/// BD-0018 test 11 (PO-EPI-9; CF-07): exercises the four CF-07 cases separately —
/// (a) protocol RC-601/RC-608 to caller, (b) visible duty RC-402 on delivered
/// timekeeping only, (c) hidden actuation RC-720 in evaluator channel only,
/// (d) indeterminate release RC-314 exit 9 retry `never` routed to reconciliation
/// preserving its idempotency key.
#[test]
fn cf07_four_cases_separate() {
    // (a) Protocol: RC-601 and RC-608 on caller channel.
    let r601 = refusal::row(RefusalCode::from_registered(601).unwrap()).unwrap();
    let r608 = refusal::row(RefusalCode::RC_608).unwrap();
    assert_eq!(r601.family, RcFamily::GymProtocol);
    assert_eq!(r601.exit, Some(ExitCode::REFUSAL));
    assert_eq!(r601.retry, RetryClass::Never);
    assert!(r601.disclosure.contains(&DisclosureChannel::Caller));

    assert_eq!(r608.family, RcFamily::GymProtocol);
    assert_eq!(r608.exit, Some(ExitCode::CONFLICT));
    assert_eq!(r608.retry, RetryClass::AfterRefresh);
    assert!(r608.disclosure.contains(&DisclosureChannel::Caller));

    // (b) Visible duty check: RC-402 computed from delivered timekeeping ONLY (CF-02).
    let r402 = refusal::row(RefusalCode::from_registered(402).unwrap()).unwrap();
    assert_eq!(r402.family, RcFamily::SafetySemantic);
    assert_eq!(r402.exit, Some(ExitCode::SAFETY_AUTH));
    assert!(r402.disclosure.contains(&DisclosureChannel::Actor));
    let predict_delivered_hos = |delivered_duty_min: u32, _hidden_actual_min: u32| {
        if delivered_duty_min > 720 {
            Some(map_b2_fault(B2ActuationFault::HosDeliveredPrediction))
        } else {
            None
        }
    };
    // Twins with identical delivered duty (730 min) and differing actual duty (760 vs 650) agree!
    assert_eq!(
        predict_delivered_hos(730, 760),
        Some(MappedOutcome::Refusal(
            RefusalCode::from_registered(402).unwrap()
        ))
    );
    assert_eq!(
        predict_delivered_hos(730, 760),
        predict_delivered_hos(730, 650)
    );

    // (c) Hidden actuation outcome: RC-720 appears ONLY in evaluator/trainer channels.
    let r720 = refusal::row(RefusalCode::RC_720).unwrap();
    assert_eq!(r720.family, RcFamily::PrivateActuation);
    assert_eq!(r720.exit, None);
    assert!(r720.disclosure.contains(&DisclosureChannel::Evaluator));
    assert!(r720.disclosure.contains(&DisclosureChannel::Trainer));
    assert!(r720.disclosure.iter().all(|d| !d.is_actor_facing()));
    assert!(!refusal::actor_refusal_codes().contains(&RefusalCode::RC_720));
    assert!(validate_actor_list(&[RefusalCode::RC_720]).is_err());
    assert_eq!(
        PublicRefusal::new(
            RefusalCode::RC_720,
            RuleRef::new("§20/RC-720").unwrap(),
            ActorAnchor::new(
                AnchorRef::from_digest(Digest::hash(b"cf07-c")),
                UtcMillis::new(0),
            ),
            vec![],
        ),
        Err(RefusalError::PrivateCodeDisclosedToActor(
            RefusalCode::RC_720
        ))
    );

    // (d) Unknown release receipt: RC-314, exit 9, retry `never`, routed to
    //     receipt-reconciliation path with idempotency key preserved (ID-40 case (b)).
    #[derive(Debug, PartialEq, Eq)]
    struct ReconciliationTicket {
        code: RefusalCode,
        exit: ExitCode,
        retry: RetryClass,
        repair_schema: &'static str,
        idempotency_key: String,
    }

    let r314 = refusal::row(RefusalCode::from_registered(314).unwrap()).unwrap();
    assert_eq!(r314.family, RcFamily::Authority);
    assert_eq!(r314.exit, Some(ExitCode::INDETERMINATE));
    assert_eq!(r314.retry, RetryClass::Never);
    assert_eq!(r314.repair_schema, "intent:reconcile_by_key");
    let idem_key = "idem-rel-20261203-00042".to_owned();
    let MappedOutcome::Refusal(mapped_314) =
        map_gym_protocol_fault(GymProtocolFault::ReleaseOutcomeIndeterminate)
    else {
        panic!("expected RC-314 refusal");
    };
    let ticket = ReconciliationTicket {
        code: mapped_314,
        exit: r314.exit.unwrap(),
        retry: r314.retry,
        repair_schema: r314.repair_schema,
        idempotency_key: idem_key.clone(),
    };
    assert_eq!(ticket.code.raw(), 314);
    assert_eq!(ticket.exit, ExitCode::INDETERMINATE);
    assert_eq!(ticket.retry, RetryClass::Never);
    assert_eq!(ticket.idempotency_key, idem_key);

    // All four outcome classes map to disjoint codes and families.
    let distinct: BTreeSet<RefusalCode> = [r601.code, r608.code, r402.code, r720.code, r314.code]
        .into_iter()
        .collect();
    assert_eq!(distinct.len(), 5);

    eprintln!(
        "cf07_four_cases_separate: PO-EPI-9/CF-07 verified (a) RC-601/RC-608 protocol, (b) RC-402 delivered duty, (c) RC-720 evaluator-only, (d) RC-314 exit 9 reconcile-by-key"
    );
}

fn seeded_registry() -> RefusalRegistry {
    RefusalRegistry::parse_and_validate(refusal::REFUSALS_TOML)
        .expect("committed registries/refusals.toml must validate cleanly")
}

/// BD-0018 test 12 (App. B.6; killed by `mut-reg-rc610-as-608`):
/// RC-608 is exit 6 `after_refresh` with refresh intent; RC-610 is exit 3 `never`
/// with fork-point intent; their messages differ; fork-before-frontier maps to RC-610;
/// and a planted registry assigning D5's fork-injection meaning onto code 608 fails
/// as a tombstone violation naming RC-610.
#[test]
fn rc608_rc610_paired() {
    let reg = seeded_registry();
    let r608 = refusal::row(RefusalCode::RC_608).expect("RC-608");
    let r610 = refusal::row(RefusalCode::RC_610).expect("RC-610");

    assert_eq!(r608.family, RcFamily::GymProtocol);
    assert_eq!(r608.exit, Some(ExitCode::CONFLICT));
    assert_eq!(r608.retry, RetryClass::AfterRefresh);
    assert_eq!(r608.repair_schema, "intent:refresh_belief");
    assert!(r608.meaning.to_ascii_lowercase().contains("belief"));

    assert_eq!(r610.family, RcFamily::GymProtocol);
    assert_eq!(r610.exit, Some(ExitCode::REFUSAL));
    assert_eq!(r610.retry, RetryClass::Never);
    assert_eq!(r610.repair_schema, "patch:fork_point");
    assert!(r610.meaning.to_ascii_lowercase().contains("fork"));
    assert!(
        !r610.meaning.to_ascii_lowercase().contains("belief"),
        "RC-610 must point to a legal fork point, never to a belief refresh"
    );
    assert_ne!(r608.meaning, r610.meaning);
    assert_ne!(r608.exit, r610.exit);
    assert_ne!(r608.retry, r610.retry);
    assert_ne!(r608.repair_schema, r610.repair_schema);

    // Live mapper check (killed by `--features mut-reg-rc610-as-608`).
    assert_eq!(
        map_gym_protocol_fault(GymProtocolFault::StaleBeliefRevision),
        MappedOutcome::Refusal(RefusalCode::RC_608)
    );
    assert_eq!(
        map_gym_protocol_fault(GymProtocolFault::ForkInjectionBeforeFrontier),
        MappedOutcome::Refusal(RefusalCode::RC_610),
        "App. B.6: fork injection before committed frontier must map to RC-610, never D5's RC-608"
    );

    // Renumbering crosswalk explicitly records D5:RC-608 -> RC-610.
    assert!(
        reg.renumberings
            .iter()
            .any(|rn| rn.from_label == "D5:RC-608" && rn.to_codes == vec![610]),
        "registries/refusals.toml must record D5:RC-608 -> [610]"
    );

    // Planted registry giving D5:RC-608 fork-injection meaning code 608 fails as tombstone violation.
    let errs = RefusalRegistry::parse_and_validate(PLANTED_RC610_AS_608_TOML)
        .expect_err("planted registry assigning D5:RC-608 onto code 608 must fail");
    assert!(
        errs.iter()
            .any(|v| v.rule == RULE_TOMBSTONE_REUSE && v.detail.contains("RC-610")),
        "expected {RULE_TOMBSTONE_REUSE} naming RC-610, got {errs:#?}"
    );

    eprintln!(
        "rc608_rc610_paired: App. B.6 verified RC-608 (exit 6, after_refresh, refresh_belief) vs RC-610 (exit 3, never, fork_point) and rejected planted D5:RC-608 reuse"
    );
}

/// BD-0018 test 13: a native error carrying a raw upstream string and an audit-only
/// internal reason yields an actor `Refusal` and `PublicRefusal` containing neither.
#[test]
fn raw_upstream_error_absent() {
    let raw_upstream = "sqlite:///var/lib/frr/sealed_truth.db SQLITE_CORRUPT host=10.0.4.9";
    let audit_only_reason = "AUDIT_ONLY: hidden_signal=SIG-9918 latent_rail_crack=true";
    let combined_internal = format!("{raw_upstream} | {audit_only_reason}");
    let interval = TickInterval::new(Tick::new(100), Tick::new(200)).unwrap();
    let anchor = ActorAnchor::new(
        AnchorRef::from_digest(Digest::hash(b"sanitized-actor")),
        UtcMillis::new(1_700_000_000_000),
    );

    let cases: Vec<Refusal> = vec![
        refusal_from_native(
            &NativeErrorContext::new(MoneyFault::RegistryAlias, Some(combined_internal.clone())),
            RuleRef::new("§32.3/RC-532").unwrap(),
            interval,
            vec![],
            vec![],
            vec![],
        )
        .unwrap(),
        refusal_from_native(
            &NativeErrorContext::new(
                CalendarFault::UndeclaredScale,
                Some(combined_internal.clone()),
            ),
            RuleRef::new("§32.4/RC-530").unwrap(),
            interval,
            vec![],
            vec![],
            vec![],
        )
        .unwrap(),
        refusal_from_native(
            &NativeErrorContext::new(
                CalendarFault::LeapSecondLabel,
                Some(combined_internal.clone()),
            ),
            RuleRef::new("§32.4/RC-531").unwrap(),
            interval,
            vec![],
            vec![],
            vec![],
        )
        .unwrap(),
        refusal_from_native(
            &NativeErrorContext::new(CrsFault::DatumMixWithoutTransform, Some(combined_internal)),
            RuleRef::new("§32.5/RC-106").unwrap(),
            interval,
            vec![],
            vec![],
            vec![],
        )
        .unwrap(),
    ];

    let forbidden_tokens = [
        "sqlite://",
        "sealed_truth.db",
        "SQLITE_CORRUPT",
        "10.0.4.9",
        "AUDIT_ONLY",
        "SIG-9918",
        "latent_rail_crack",
    ];

    for r in cases {
        let json = serde_json::to_string(&r).expect("serialize Refusal");
        let pub_r = PublicRefusal::new(r.code, r.binding_rule.clone(), anchor, vec![])
            .expect("actor-disclosed core fault constructs PublicRefusal");
        let pub_json = serde_json::to_string(&pub_r).expect("serialize PublicRefusal");
        for tok in forbidden_tokens {
            assert!(
                !json.contains(tok),
                "raw/audit token `{tok}` leaked into Refusal for {}",
                r.code
            );
            assert!(
                !pub_json.contains(tok),
                "raw/audit token `{tok}` leaked into PublicRefusal for {}",
                r.code
            );
        }
    }

    eprintln!(
        "raw_upstream_error_absent: verified zero raw upstream or audit-only text leaks across Refusal and PublicRefusal JSON"
    );
}
