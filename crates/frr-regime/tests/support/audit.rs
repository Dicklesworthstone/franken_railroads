//! Synthetic audit inputs over the sealed BD-0087 example. All sources
//! are local fixtures. Only the auditor computes the disposition.
use frr_core::Digest;
use frr_regime::{audit::*, *};
use frr_src::custody::Snapshot;
use frr_store::object::BlobRef;
use std::collections::BTreeMap;

pub const LAW: &[u8] = include_bytes!(
    "../../../../fixtures/regime/blobs/0816e675fb93952dccf24549f8023c741140556908850715179a9309781acde2"
);
const NOTICE: &[u8] = include_bytes!(
    "../../../../fixtures/regime/blobs/48ae3c1f026be06c86b30fc16c3db0527e25e4090e68753b5bdb6d6b37acfe58"
);
const STAY: &[u8] = b"Synthetic docket only. HYPOTHESIS. Court review with an unresolved stay.";

pub struct Fixture {
    pub input: AuditArchive,
    pub bytes: BTreeMap<Digest, Vec<u8>>,
}

fn capture(register: &mut RegisterArchive, body: &[u8]) -> Attempt {
    let mut manifest = register.snapshots[0].manifest.clone();
    manifest.retrieved_at = register.as_of.start_of_day().unwrap();
    manifest.raw = vec![BlobRef::for_bytes(body)];
    let snapshot = Snapshot::seal(manifest.clone()).id();
    register.snapshots.push(PinnedManifest {
        id: snapshot,
        manifest,
    });
    Attempt::Captured {
        snapshot,
        digest: Digest::hash(body),
    }
}

impl Fixture {
    pub fn clean() -> Self {
        let mut register: RegisterArchive =
            serde_json::from_slice(include_bytes!("../../../../fixtures/regime/register.json"))
                .unwrap();
        assert!(register.synthetic);
        register.reviewed_actions.push(register.actions[0].digest());
        let today = register.as_of;
        let check = capture(&mut register, LAW);
        let view = register.clone().open().unwrap();
        let dockets = DocketReceipts {
            register_revision: view.audit_revision(),
            docket: view.docket_cursor(),
            observations: register
                .laws
                .iter()
                .map(|law| Observation {
                    row: law.id,
                    previous_at: law.verified_on.start_of_day().unwrap(),
                    checked_at: today.start_of_day().unwrap(),
                    attempts: vec![check],
                    review: None,
                    planted_error: false,
                })
                .collect(),
        };
        Self {
            input: AuditArchive {
                register,
                today,
                dockets,
            },
            bytes: [LAW, NOTICE]
                .map(|body| (Digest::hash(body), body.to_vec()))
                .into(),
        }
    }

    pub fn rebind(&mut self) {
        let view = self.input.register.clone().open().unwrap();
        self.input.dockets.register_revision = view.audit_revision();
        self.input.dockets.docket = view.docket_cursor();
    }

    pub fn capture(&mut self, body: &[u8]) -> Attempt {
        self.bytes.insert(Digest::hash(body), body.to_vec());
        capture(&mut self.input.register, body)
    }

    pub fn planted() -> Self {
        let mut fixture = Self::clean();
        let row = &mut fixture.input.register.laws[1];
        assert_eq!(row.id, LawVersionId::new_checked(1145));
        let obs = &mut fixture.input.dockets.observations[1];
        obs.planted_error = true;
        obs.review = Some(Review {
            reviewer: Digest::hash(b"fixture: independent reading of synthetic vacatur"),
            source: Digest::hash(LAW),
            quote: "Part 1145: vacated in this example, with remand pending.".into(),
            status: row.status.clone(),
            valid: row.valid,
            successor: None,
        });
        row.status = LawStatus::InForce;
        fixture.rebind();
        fixture
    }

    pub fn record_stay(&mut self, target: LawVersionId) {
        self.capture(STAY);
        let today = self.input.today;
        self.input.register.actions.push(DocketAction {
            id: DocketActionId::new(789),
            docket: DocketRef::new("fixture stay 789").unwrap(),
            targets: vec![target],
            kind: DocketKind::CourtReview,
            status: DocketStatus::UnderReview,
            date: today,
            sources: vec![SourceRef {
                url: "fixture:stay-789".into(),
                retrieved: today,
                digest: Digest::hash(STAY),
            }],
            verified_on: today,
        });
        self.rebind();
    }

    pub fn stay() -> Self {
        let mut fixture = Self::clean();
        fixture.record_stay(LawVersionId::new_checked(1144));
        fixture
    }
}
