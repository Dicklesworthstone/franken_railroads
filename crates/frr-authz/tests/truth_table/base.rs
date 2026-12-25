//! Decode the product independently of the generator's nested loops. Each
//! compressed run must end inside a cell, even when its neighbours agree.
use crate::support::d;
use frr_authz::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::OnceLock;

pub const N: usize = 172_800;
const PER_CELL: usize = 120;
const DESKS: [&str; 8] = [
    "Dispatch",
    "Yard",
    "Commercial",
    "Commercial",
    "Power",
    "Crew",
    "Dispatch",
    "Capital",
];
const PRINCIPALS: [PrincipalKind; 3] = [
    PrincipalKind::Llm,
    PrincipalKind::Human,
    PrincipalKind::Foil,
];
const STATES: [DelegationState; 5] = [
    DelegationState::None,
    DelegationState::Live {
        epoch: DelegationEpoch(3),
    },
    DelegationState::Suspended,
    DelegationState::Revoked,
    DelegationState::Expired,
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vectors {
    schema: String,
    matrix: String,
    axes: Value,
    encoding: String,
    cells: Vec<Cell>,
    vectors: usize,
    pub overlays: Value,
}

#[derive(Deserialize)]
struct Cell(usize, usize, usize, usize, Vec<(usize, u16)>);

pub fn vectors() -> &'static Vectors {
    static DATA: OnceLock<Vectors> = OnceLock::new();
    DATA.get_or_init(|| {
        let v: Vectors = serde_json::from_str(include_str!("../../../../fixtures/authz/vectors.json")).unwrap();
        let m = PolicyMatrix::installed().unwrap();
        assert_eq!(v.schema,"frr-authz-vectors/1");
        assert_eq!(v.matrix,m.policy().digest.to_string());
        assert_eq!(v.encoding,"mode rung slot release indexes, then [count,code] runs in principal target delegation exposure_fits pin order (pin fastest); 0 = Admit");
        assert_eq!(v.axes,json!({
            "mode":["sim","replay","shadow","recommend","delegated"],
            "rung":["R0","R1","R2","R3","R4","R5"],
            "slot":["EC-0","EC-1","EC-2","EC-3","EC-4s","EC-4 other","EC-5 slot","EC-6"],
            "release":["S","A","L","D","H","T"],
            "desk_for_slot":DESKS, "principal":["agent","human","foil"], "target":["sandbox","real"],
            "delegation":["none","live","suspended","revoked","expired"], "live_epoch":3,
            "exposure_fits":[true,false], "pin":["strong","weak"]
        }));
        assert_eq!(v.cells.len(),1440);
        assert_eq!(v.vectors,N);
        v
    })
}

pub fn walk(mut visit: impl FnMut(usize, AuthQuery, u16)) {
    let mut n = 0;
    for (index, Cell(m, r, s, t, runs)) in vectors().cells.iter().enumerate() {
        assert_eq!(
            [*m, *r, *s, *t],
            [index / 288, index / 48 % 6, index / 6 % 8, index % 6],
            "cell {index}"
        );
        let desk = desk_kind(DESKS[*s]).unwrap();
        let mut start = 0;
        for &(count, rc) in runs {
            assert!(
                (1..=PER_CELL - start).contains(&count),
                "cell {index}, offset {start}, run {count}"
            );
            for k in start..start + count {
                let q = AuthQuery {
                    mode: MODES[*m],
                    rung: RUNGS[*r],
                    slot: SLOTS[*s],
                    release: RELEASES[*t],
                    principal: PRINCIPALS[k / 40],
                    target: [Target::Sandbox, Target::Real][k / 20 % 2],
                    delegation: STATES[k / 4 % 5],
                    exposure_fits: [true, false][k / 2 % 2],
                    pin: [Pin::Strong, Pin::Weak][k % 2],
                    desk,
                };
                visit(n, q, rc);
                n += 1;
            }
            start += count;
        }
        assert_eq!(start, PER_CELL, "partial run at cell {index}");
    }
    assert_eq!(n, N);
}

pub fn expected(release: ReleaseType, code: u16) -> Decision {
    use ReleaseType::*;
    if code != 0 {
        return Decision::Refuse(RcCode::from_registered(code).unwrap());
    }
    Decision::Admit(Requirements {
        human_tokens: u8::from(release == HumanApproval),
        strong_pin: release == Standing,
        live_monitors: release == Standing,
        exposure_fit: matches!(release, HumanApproval | Standing),
        standing_basis: release == Standing,
        exposure_receipt: release == Standing,
    })
}

pub fn schema(release: ReleaseType, rc: u16) -> Option<&'static str> {
    use ReleaseType::*;
    (rc == 0).then_some(match release {
        SimApply => "sim.apply/1",
        Advice => "advice/1",
        ShadowLog => "shadow.log/1",
        Draft => "draft/1",
        HumanApproval => "approval.human/1",
        Standing => "release.standing/1",
    })
}

pub fn status() -> (StatusScope, VerifiedReleaseStatus) {
    let scope = StatusScope {
        draft: d(0x11),
        route: RouteRef::new_checked(d(0x22)),
    };
    let status = decode_release_status(
        include_bytes!("../../../../fixtures/authz/release-status/in-scope.json"),
        &scope,
    )
    .unwrap();
    (scope, status)
}

pub fn check(
    q: AuthQuery,
    code: u16,
    i: usize,
    scope: &StatusScope,
    status: &VerifiedReleaseStatus,
) -> Decision {
    use ReleaseType::*;
    let m = PolicyMatrix::installed().unwrap();
    let want = expected(q.release, code);
    // D and T are different constructors. H/S/L/A have no constructor at all.
    for role in RELEASES {
        let projected = if role == q.release && matches!(role, Draft | Standing) {
            want
        } else {
            expected(role, 308)
        };
        assert_eq!(
            m.constructor(&q, role),
            projected,
            "constructor {role:?}, vector {i} {q:?}"
        );
    }
    let routed = EffectRouter(m).route(&q);
    assert_eq!(routed, want, "EffectRouter, vector {i} {q:?}");
    let envelope = EnvelopeRules(m).render(&q, scope, Some(status));
    assert_eq!(envelope.decision, want, "EnvelopeRules, vector {i} {q:?}");
    assert_eq!(
        envelope.execution_authorized(),
        code == 0 && q.rung >= RUNGS[4] && matches!(q.release, HumanApproval | Standing),
        "execution flag, vector {i} {q:?}"
    );
    assert_eq!(
        ReceiptRules(m).plan(&q),
        (want, schema(q.release, code)),
        "ReceiptRules, vector {i} {q:?}"
    );
    routed
}

/// The digest covers the observed decisions in vector order. Code zero is
/// admission. The other three projections and all requirements must agree
/// before the routed decision contributes its two big-endian bytes.
pub fn run() -> Digest {
    let (scope, status) = status();
    let mut bytes = Vec::with_capacity(2 * N);
    walk(|i, q, code| {
        let result = match check(q, code, i, &scope, &status) {
            Decision::Admit(_) => 0,
            Decision::Refuse(rc) => rc.raw(),
        };
        bytes.extend_from_slice(&result.to_be_bytes());
    });
    assert_eq!(bytes.len(), 2 * N);
    Digest::hash(&bytes)
}
