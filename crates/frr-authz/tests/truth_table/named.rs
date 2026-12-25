//! A closed, hand-authored set of outcomes independent of gen-authz.
use crate::{intake, overlays, support::*};
use frr_authz::*;
use frr_core::ids::DistrictId;
use std::collections::BTreeMap;

type Outcomes = BTreeMap<String, BTreeMap<String, u16>>;

/// Consume once, so a missing or renamed row, or an unexecuted example,
/// cannot pass by silently shrinking the set.
fn rc(rows: &mut Outcomes, group: &str, name: &str) -> Result<u16, String> {
    rows.get_mut(group)
        .and_then(|g| g.remove(name))
        .ok_or_else(|| format!("missing required outcome {group}.{name}"))
}

fn sandbox() -> String {
    let copy = intake::seed();
    // Both plants keep a syntactically valid registry. The wrong slot
    // remains a legitimate Commercial slot, the other connector exists.
    #[cfg(feature = "mut-authz-wrong-slot-mapping")]
    let copy = {
        eprintln!("MUTANT_ACTIVATED: mut-authz-wrong-slot-mapping (spot classified as binding)");
        copy.replacen(
            r#"schema = "commercial.quote/1", desk = "Commercial", slot = "EC-2""#,
            r#"schema = "commercial.quote/1", desk = "Commercial", slot = "EC-3""#,
            1,
        )
    };
    #[cfg(feature = "mut-authz-wrong-connector-op")]
    let copy = {
        eprintln!("MUTANT_ACTIVATED: mut-authz-wrong-connector-op (quote bound to call)");
        copy.replacen(
            r#"connector_op = "post_quote""#,
            r#"connector_op = "post_call""#,
            1,
        )
    };
    copy
}

pub fn exercise(text: &str) -> Result<(), String> {
    let mut rows: Outcomes =
        toml::from_str(text).map_err(|err| format!("named examples: {err}"))?;
    let n: usize = rows.values().map(BTreeMap::len).sum();
    let source = sandbox();
    let m = PolicyMatrix::load(&source).unwrap();
    let fixture = Fixture::new();
    let f = &fixture;
    for (name, reg, q, desk, bytes, role) in [
        (
            "crew",
            intake::crew_route(),
            crew(),
            DeskId::Crew(DistrictId::new(1)),
            payload("crew.call/1", "job"),
            RoleRef(d(41)),
        ),
        (
            "plan",
            intake::registered(103, "sandbox-plan", "publish_plan"),
            intake::plan(),
            DeskId::OpPlan,
            payload("plan.publish/1", "plan"),
            RoleRef(d(42)),
        ),
    ] {
        let route = intake::bound(&reg);
        let input = OperationInput {
            operation: reg.operation,
            payload: &bytes,
            route: &route,
            registered: Some(&reg),
        };
        let human = AuthQuery {
            principal: PrincipalKind::Human,
            ..q
        };
        intake::draft(&m, q, input, desk, rc(&mut rows, name, "agent_draft")?);
        let key = if name == "crew" {
            "crew_office_h"
        } else {
            "officer_h"
        };
        intake::human(
            key,
            &m,
            human,
            input,
            &[role],
            &[role],
            rc(&mut rows, name, key)?,
        );
        if name == "crew" {
            intake::human(
                "agent asks H",
                &m,
                q,
                input,
                &[role],
                &[role],
                rc(&mut rows, name, "agent_h")?,
            );
            intake::human(
                "wrong role",
                &m,
                human,
                input,
                &[role],
                &[RoleRef(d(42))],
                rc(&mut rows, name, "wrong_role_h")?,
            );
            intake::human(
                "connector disabled",
                &m,
                human,
                OperationInput {
                    registered: None,
                    ..input
                },
                &[role],
                &[role],
                rc(&mut rows, name, "connector_disabled")?,
            );
            intake::standing(
                "crew asks T",
                &m,
                AuthQuery {
                    release: ReleaseType::Standing,
                    ..q
                },
                input,
                &f.terms,
                f.evidence(),
                rc(&mut rows, name, "agent_t")?,
            );
        }
    }

    let q = spot();
    for (name, query) in [
        ("sandbox", q),
        (
            "real",
            AuthQuery {
                target: Target::Real,
                ..q
            },
        ),
        (
            "weak_pin",
            AuthQuery {
                pin: Pin::Weak,
                ..q
            },
        ),
        (
            "revoked",
            AuthQuery {
                delegation: DelegationState::Revoked,
                ..q
            },
        ),
        (
            "suspended",
            AuthQuery {
                delegation: DelegationState::Suspended,
                ..q
            },
        ),
        (
            "expired",
            AuthQuery {
                delegation: DelegationState::Expired,
                ..q
            },
        ),
    ] {
        intake::standing(
            name,
            &m,
            query,
            f.input(),
            &f.terms,
            f.evidence(),
            rc(&mut rows, "quote", name)?,
        );
    }
    let previous = GrantTerms {
        epoch: DelegationEpoch(f.terms.epoch.0 - 1),
        ..f.terms.clone()
    };
    intake::standing(
        "previous epoch",
        &m,
        q,
        f.input(),
        &previous,
        f.evidence(),
        rc(&mut rows, "quote", "previous_epoch")?,
    );
    intake::draft(
        &m,
        AuthQuery {
            release: ReleaseType::Draft,
            ..q
        },
        f.input(),
        f.terms.desk,
        rc(&mut rows, "quote", "zero_estimate_draft")?,
    );

    intake::contract(&m, f, d(14), rc(&mut rows, "contract", "default")?);
    let enabled = PolicyMatrix::load(&toml::to_string(&intake::od03(&source)).unwrap()).unwrap();
    intake::contract(
        &enabled,
        f,
        d(14),
        rc(&mut rows, "contract", "bounded_model")?,
    );
    intake::contract(
        &enabled,
        f,
        d(15),
        rc(&mut rows, "contract", "other_model")?,
    );
    for (group, cases) in [("basis", overlays::BASIS), ("exposure", overlays::EXPOSURE)] {
        for name in cases {
            overlays::scope_example(&m, f, group, name, rc(&mut rows, group, name)?)?;
        }
    }

    shared_cap(&mut rows, f)?;
    let refused = EffectRouter(&m)
        .payload(&q, id(101), br#"{"act":"route"}"#)
        .unwrap_err();
    assert_eq!(refused.code.raw(), rc(&mut rows, "movement", "route")?);
    assert_eq!(refused.act, Some(Act::Route));
    let advice = refused.render();
    assert!(
        advice.contains("advice") && !advice.contains("unlawful"),
        "{advice}"
    );
    assert!(
        rows.values().all(BTreeMap::is_empty),
        "unexecuted rows {rows:?}"
    );
    eprintln!("checked {n} hand-authored outcomes including {advice}");
    Ok(())
}

fn shared_cap(rows: &mut Outcomes, f: &Fixture) -> Result<(), String> {
    let cap = &f.terms.cap;
    let epoch = f.terms.epoch;
    let row = CapRow::new(cap.cap, epoch, vec![]).unwrap();
    let mut ledger =
        ExposureLedger::new(f.terms.company, BTreeMap::from([(cap.row, row)])).unwrap();
    let check = |ledger: &ExposureLedger, pending, committed| {
        let row = ledger.row(&cap.row).unwrap();
        assert_eq!(
            (row.pending(), row.committed()),
            (money(pending), money(committed))
        );
        assert!(row.committed().checked_add(row.pending()).unwrap().minor() <= row.cap.minor());
    };
    let first = EffectId::new_checked(1);
    let second = EffectId::new_checked(2);
    let reserve = |ledger: &mut ExposureLedger, id, amount| {
        ledger
            .try_reserve(id, money(amount), &[cap.row], epoch)
            .err()
            .map_or(0, RcCode::raw)
    };
    assert_eq!(
        reserve(&mut ledger, first, 1_500_000),
        rc(rows, "shared_cap", "first")?
    );
    check(&ledger, 1_500_000, 0);
    let prior = ledger.clone();
    assert_eq!(
        reserve(&mut ledger, second, 1_100_000),
        rc(rows, "shared_cap", "second")?
    );
    assert_eq!(prior, ledger);
    ledger.release_pending(first).unwrap();
    check(&ledger, 0, 0);
    assert_eq!(
        reserve(&mut ledger, second, 1_100_000),
        rc(rows, "shared_cap", "retry_after_cancel")?
    );
    check(&ledger, 1_100_000, 0);
    ledger
        .try_commit(second, at(123), RateScopeRef::new_checked(d(37)))
        .unwrap();
    check(&ledger, 0, 1_100_000);
    Ok(())
}
