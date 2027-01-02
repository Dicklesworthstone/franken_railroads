//! Real operating-reader paths with fixture-only evidence.
use super::{
    cases::{self, DAY, T0, claim_id, hash},
    operating::{RIGHT, SCOPES, trial},
};
use frr_cli::{Context, RightsRead, run_with_rights_query};
use frr_core::{lane::Taint, time::UtcMillis};
use frr_net::{
    parity::READ_SCOPE,
    rights::{
        HalfOpenCivil, When,
        view::{Origin, Permission, Request},
    },
    schema::FacilityId,
};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const QUERY: &[&str] = &["net", "rights", "query"];
const END: i64 = T0 + 2 * DAY;

fn invoke(reader: RightsRead<'_>, args: &[&str], code: u16) -> Value {
    let out = run_with_rights_query(
        &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        &Context {
            cwd: std::env::current_dir().unwrap(),
            state_home: None,
            stdout_tty: false,
            frr_robot: None,
        },
        reader,
    );
    assert_eq!(out.stdout.lines().count(), 1, "{out:?}");
    let env: Value = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(env["read_scope"], "record", "{env}");
    assert_eq!(env["reality"], "no-claim");
    assert!(env["claim_type"].is_null());
    assert_eq!(env["data_digest"], frr_cli::data_digest(&env["data"]));
    assert!(!out.stdout.contains("SyntheticControl") && !out.stdout.contains("overhead-local"));
    if code == 0 {
        assert_eq!(out.exit, 0, "{env}");
        assert_eq!(env["event"], "frr.net.rights/1");
        assert_eq!(env["data"]["op"], "query");
        assert_eq!(env["data"]["support"], "BoundReleaseSet");
        assert_eq!(env["data"]["admitted"], true);
        assert_eq!(env["data"]["served"], true);
        assert_eq!(
            env["artifact_digest"],
            format!("blake3:{}", frr_cli::data_digest(&env["data"]))
        );
        assert_eq!(env["data"]["before"], env["data"]["after"]);
        assert_eq!(env["anchor_before"], env["anchor_after"]);
        assert!(env["anchor_before"].is_string());
    } else {
        assert_eq!(env["refusal"]["code"], format!("RC-{code}"), "{env}");
        assert_eq!(
            out.exit,
            match code {
                300..400 => 7,
                543 => 8,
                _ => 3,
            }
        );
        for key in [
            "receipt_refs",
            "anchor_before",
            "anchor_after",
            "artifact_digest",
        ] {
            assert!(env[key].is_null(), "{key} exposed");
        }
        for key in [
            "service",
            "answer",
            "register_claims",
            "members",
            "projection_receipt",
        ] {
            assert!(env["data"][key].is_null(), "{key} exposed");
        }
    }
    env
}

#[test]
fn admitted_service_binds_the_requested_window_register_and_full_width_keys() {
    trial(SCOPES, |reader, _, _| {
        let typed = reader.read().unwrap();
        let projection = typed.physical.receipt();
        assert_eq!(typed.answer.origin, Origin::Record(projection.merkle_root));
        assert_eq!(typed.answer.permission, Permission::Supported);
        let instant = invoke(reader, QUERY, 0);
        let data = &instant["data"];
        let answer = &data["answer"];
        let leg = &answer["legs"][0];
        let expected: BTreeSet<_> = (2..=6).map(claim_id).collect();
        assert_eq!(typed.claims, expected);
        assert_eq!(
            data["register_claims"],
            json!(expected.iter().map(|id| id.digest()).collect::<Vec<_>>())
        );
        assert!(
            data["attributions"]
                .as_array()
                .unwrap()
                .contains(&json!(hash(b"docket attribution")))
        );
        assert_eq!(data["coherence"], "StructuralOnly");
        assert_eq!(data["merkle_root"], projection.merkle_root.to_string());
        assert_eq!(data["graph_digest"], json!(typed.physical.graph().digest()));
        assert_eq!(data["projection_receipt"], json!(projection.digest()));
        assert_eq!(
            instant["receipt_refs"],
            json!([format!("blake3:{}", projection.digest())])
        );
        assert_eq!(data["service"]["effective_ms"], T0 + DAY);
        assert!(data["service"]["end_exclusive_ms"].is_null());
        assert_eq!(
            data["service"]["endpoints"]["destination"],
            u128::MAX.to_string()
        );
        assert_eq!(answer["permission"], "Supported");
        assert_eq!(answer["connectivity"]["state"], "Path");
        assert_eq!(leg["right"], RIGHT.to_string());
        assert_eq!(leg["endpoints"], data["service"]["endpoints"]);
        assert_eq!(leg["evidence"], claim_id(5).digest().to_string());
        assert_eq!(leg["rule"]["determination"], json!(claim_id(4).digest()));
        assert_eq!(
            leg["passage_mm"],
            typed.answer.legs[0].route[0].span.length().get()
        );

        let window = |end| {
            When::During(HalfOpenCivil::new(UtcMillis::new(T0 + DAY), UtcMillis::new(end)).unwrap())
        };
        let journey = invoke(
            RightsRead {
                when: window(END),
                ..reader
            },
            QUERY,
            0,
        );
        assert_eq!(journey["data"]["service"]["end_exclusive_ms"], END);
        assert_eq!(journey["data"]["answer"]["permission"], "Supported");
        assert_ne!(journey["receipt_refs"], instant["receipt_refs"]);
        assert_ne!(journey["artifact_digest"], instant["artifact_digest"]);
        // The facility evidence expires exactly at END.
        invoke(
            RightsRead {
                when: window(END + 1),
                ..reader
            },
            QUERY,
            250,
        );
        eprintln!(
            "Cab checked the dated path, grant, instrument, parent document, full-width IDs and exact end of facility support"
        );
    });
}

#[test]
fn report_identity_tracks_the_request_even_on_the_same_physical_projection() {
    trial(SCOPES, |reader, _, _| {
        let original = invoke(reader, QUERY, 0);
        let service = Request {
            traffic: "coal".into(),
            ..reader.service.clone()
        };
        let denied = invoke(
            RightsRead {
                service: &service,
                ..reader
            },
            QUERY,
            0,
        );
        let answer = &denied["data"]["answer"];
        assert_eq!(
            answer["connectivity"],
            original["data"]["answer"]["connectivity"]
        );
        assert_eq!(answer["physical"], json!([RIGHT.to_string()]));
        assert_eq!(answer["permission"], "OutsideScope");
        assert_eq!(answer["legs"], json!([]));
        assert_eq!(answer["findings"][0]["predicate"], "Traffic");
        assert_eq!(answer["findings"][0]["right"], RIGHT.to_string());
        assert_eq!(denied["receipt_refs"], original["receipt_refs"]);
        assert_ne!(denied["artifact_digest"], original["artifact_digest"]);
        let second = Request {
            traffic: "potash".into(),
            ..service.clone()
        };
        let also = invoke(
            RightsRead {
                service: &second,
                ..reader
            },
            QUERY,
            0,
        );
        assert_eq!(also["data"]["answer"], *answer);
        assert_ne!(also["artifact_digest"], denied["artifact_digest"]);

        let mut missing = reader.service.clone();
        missing.endpoints.destination = FacilityId::new(75);
        let unresolved = invoke(
            RightsRead {
                service: &missing,
                ..reader
            },
            QUERY,
            0,
        );
        assert_eq!(unresolved["data"]["answer"]["permission"], "Unresolved");
        assert_eq!(
            unresolved["data"]["answer"]["findings"][0]["predicate"],
            "EndpointMapping"
        );
        let short = Request {
            budget: 0,
            ..reader.service.clone()
        };
        let exhausted = invoke(
            RightsRead {
                service: &short,
                ..reader
            },
            QUERY,
            0,
        );
        assert_eq!(exhausted["data"]["answer"]["exhausted"], true);
        assert_eq!(exhausted["data"]["answer"]["permission"], "Unresolved");
        eprintln!(
            "confirmed equal track evidence, separate request digests, traffic refusal, absent endpoint and budget exhaustion"
        );
    });
}

#[test]
fn independent_chart_and_right_must_still_cover_both_endpoints() {
    use frr_net::{
        coverage::ReleasePin,
        parity::NarnProjector,
        project::ProjectFault,
        rights::{graph::Fault, view::ReadFault},
        schema::{TimeBound, ValidBasis},
    };
    trial(SCOPES, |reader, _, _| {
        let baseline = invoke(reader, QUERY, 0);
        let instrument = |tag| {
            let span = &reader.ledger.claims_map()[&claim_id(tag)].time.valid;
            let ValidBasis::Instrument(id) = span.start_basis else {
                panic!("expected a witnessed start")
            };
            assert_eq!(span.end_basis, ValidBasis::Instrument(id));
            id
        };
        let track = instrument(1);
        let operating = instrument(5);
        assert_ne!(track, operating);
        for key in [track, operating] {
            for revoke in [false, true] {
                let mut carrier = reader.projector.carrier.clone();
                let validity = &mut carrier.valid_at.as_mut().unwrap().validity;
                let mut instruments = validity.instruments.clone();
                let row = instruments.get_mut(&key).unwrap();
                if revoke {
                    row.operative = false;
                } else {
                    // The requested instant is still earlier. The saved
                    // endpoint nevertheless differs from the authority.
                    row.end = Some(TimeBound::Exact(UtcMillis::new(END - 1)));
                }
                validity.instruments = &instruments;
                let projector = NarnProjector {
                    carrier,
                    pin: ReleasePin {
                        ..reader.projector.pin
                    },
                    ..*reader.projector
                };
                let denied = RightsRead {
                    projector: &projector,
                    ..reader
                };
                if key == track {
                    assert!(matches!(
                        denied.read(),
                        Err(ReadFault::Projection(ProjectFault::ReleaseMismatch))
                    ));
                } else {
                    assert!(matches!(
                        denied.read(),
                        Err(ReadFault::Register(Fault::Evidence))
                    ));
                }
                invoke(denied, QUERY, 250);
            }
        }
        assert_eq!(
            invoke(reader, QUERY, 0)["artifact_digest"],
            baseline["artifact_digest"]
        );
        eprintln!(
            "neither a valid track chart nor a valid grant can substitute for the other's revoked or changed endpoint"
        );
    });
}

#[test]
fn later_instrument_cannot_change_service_at_an_earlier_cut() {
    use frr_net::{
        ledger::LedgerStore,
        schema::{InstrumentRef, ValidBasis},
        valid_time::Evidence,
    };
    trial(SCOPES, |reader, _, _| {
        let before = invoke(reader, QUERY, 0);
        let mut extended = reader.ledger.clone();
        let mut later = extended.claims_map()[&claim_id(5)].clone();
        let ValidBasis::Instrument(old) = later.time.valid.start_basis else {
            panic!("expected a witnessed grant")
        };
        let new = InstrumentRef::new(hash(b"later operating grant"));
        let validity = reader.projector.carrier.valid_at.unwrap().validity;
        let mut instruments = validity.instruments.clone();
        let instrument = instruments[&old];
        assert!(instruments.insert(new, instrument).is_none());
        let cut = &reader.projection.as_of;
        later.supersedes = Some(later.id);
        later.id = claim_id(7);
        later.time.first_known.retrieved_at = UtcMillis::new(cut.cutoff().get() + 1);
        later.time.valid.start_basis = ValidBasis::Instrument(new);
        later.time.valid.end_basis = ValidBasis::Instrument(new);
        extended
            .admit(
                vec![later],
                Evidence {
                    instruments: &instruments,
                    ..validity
                },
            )
            .unwrap();
        // A writer can resolve both instruments. A reader of the earlier
        // record has no evidence for the later one and must never need it.
        assert_eq!(reader.ledger.current(cut), extended.current(cut));
        assert_ne!(reader.ledger.version(), extended.version());
        let after = invoke(
            RightsRead {
                ledger: &extended,
                ..reader
            },
            QUERY,
            0,
        );
        for key in ["answer", "register_claims", "attributions"] {
            assert_eq!(after["data"][key], before["data"][key], "{key}");
        }
        assert_eq!(after["data"]["answer"]["permission"], "Supported");
        eprintln!(
            "later replacement neither shadows the grant nor demands access to a future instrument"
        );
    });
}

#[test]
fn stale_grant_expired_access_and_wrong_scope_never_reach_the_control() {
    trial(&[READ_SCOPE], |reader, _, _| {
        invoke(reader, QUERY, 306);
    });
    trial(SCOPES, |reader, access, superseded| {
        invoke(reader, QUERY, 0);
        invoke(
            reader,
            &["net", "rights", "parity", "--r1", "fixture:bnsf-2025-v1"],
            302,
        );
        invoke(reader, &["net", "coverage", "--countries", "US"], 302);
        invoke(
            RightsRead {
                ledger: superseded,
                ..reader
            },
            QUERY,
            250,
        );
        invoke(
            RightsRead {
                ledger: &cases::prior(),
                ..reader
            },
            QUERY,
            250,
        );
        invoke(
            RightsRead {
                when: When::At(UtcMillis::new(T0 + DAY + 1)),
                ..reader
            },
            QUERY,
            250,
        );
        let above = Taint::new(BTreeSet::new(), true, BTreeSet::new());
        invoke(
            RightsRead {
                taint: &above,
                ..reader
            },
            QUERY,
            330,
        );
        access.0.set(false);
        invoke(reader, QUERY, 302);
        eprintln!(
            "rejected ungranted scope, parity, preview, superseded and missing evidence, wrong civil instant, lane and revoked principal"
        );
    });
}
