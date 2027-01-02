//! Fixed §26.4 cases, pinned before interpretation. These are scoped
//! inputs to the network tests, never rows for the live resolver.
use frr_core::{
    ContentHash,
    ids::EvidenceCutId,
    key::{Sha256, SnapshotId},
    quantity::Mm,
    time::UtcMillis,
};
use frr_net::{
    rights::graph::Rule,
    schema::{
        AnchorId, ClaimId, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef,
        SpanRef, TimeBound, TrackSlot, ValidWindow,
    },
};
use frr_regime::{
    Applicability, ClauseRef, ConditionRef, InstrumentRef, LawVersionId, OperationScope,
    PredicateReceiptRef, PremiseRef, RegisterArchive, ScopedRuleReceipt,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    sync::OnceLock,
};

const DATA: &[u8] = include_bytes!("../../../../fixtures/net/rights/m0.json");
const ARCHIVE: &[u8] = include_bytes!("../../../../fixtures/regime/register.json");
pub const PIN: &str = "f9403e2f79dc02d0ae92cb3a43c25cbe0e72664c1dcf6bdb94991f9dc7160af8";

pub struct Stub {
    pub receipt: ScopedRuleReceipt,
    pub predicate: String,
}
impl Stub {
    pub fn rule(&self) -> Rule {
        Rule::Law(self.receipt.rule.0, self.receipt.receipt_ref())
    }
    pub fn claim(&self) -> ClaimId {
        ClaimId::from_digest(ContentHash::hash(&self.receipt.canonical_bytes()))
    }
    pub fn premise(&self) -> &str {
        match &self.receipt.verdict {
            Applicability::Applies { .. } => "applies",
            Applicability::OutsideScope => "outside",
            Applicability::Unresolved { missing } => {
                assert_eq!(missing.len(), 1);
                missing[0].as_str()
            }
        }
    }
}
pub struct Frozen {
    pub links: Vec<(AnchorId, AnchorId, SpanRef)>,
    pub rules: BTreeMap<String, Stub>,
}
fn label(text: &str) -> ContentHash {
    ContentHash::hash(text.as_bytes())
}
fn bound(v: &Value) -> TimeBound {
    if let Some(t) = v.as_i64() {
        TimeBound::Exact(UtcMillis::new(t))
    } else {
        TimeBound::Between {
            not_before: UtcMillis::new(v[0].as_i64().unwrap()),
            not_after: UtcMillis::new(v[1].as_i64().unwrap()),
        }
    }
}
fn encoded(data: &[u8]) -> String {
    let mut result = String::with_capacity(2 * data.len());
    for b in data {
        write!(result, "{b:02x}").unwrap();
    }
    result
}

// Reconstruct from the hand-selected fields. Check both the wire bytes
// and the SHA-256 addresses independently pinned in the fixture.
fn read(bytes: &[u8], registered: &BTreeSet<LawVersionId>) -> Result<Frozen, &'static str> {
    if ContentHash::hash(bytes).to_string() != PIN {
        return Err("manifest digest");
    }
    let doc: Value = serde_json::from_slice(bytes).unwrap();
    assert_eq!(doc["format"], "frr.net.m0.scoped-rules/1");
    let mut keys = LinkIdRegistry::default();
    let mut links = Vec::new();
    for (i, row) in doc["links"].as_array().unwrap().iter().enumerate() {
        let [a, b, length]: [u64; 3] = serde_json::from_value(row.clone()).unwrap();
        let (x, y) = (AnchorId::new(a.into()), AnchorId::new(b.into()));
        let n = (i + 1) as u64;
        let key = LinkBirthKey::generated(
            SnapshotId(Sha256([65; 32])),
            x,
            y,
            n,
            Mm::ZERO,
            Mm::new(length),
        )
        .unwrap();
        let version = LinkVersionRef {
            link: keys.mint(&key).unwrap(),
            geometry_version: GeometryVersionId::new(label(&format!("M0 geometry {n}"))),
        };
        let span =
            SpanRef::linear(version, Mm::ZERO, Mm::new(length), TrackSlot::Corridor).unwrap();
        links.push((x, y, span));
    }
    let mut rules = BTreeMap::new();
    let mut ids = BTreeSet::new();
    let mut refs = BTreeSet::new();
    for row in doc["receipts"].as_array().unwrap() {
        let field = |f: &str| row[f].as_str().unwrap();
        let key = field("id");
        let law = LawVersionId::new_checked(u32::try_from(row["law"].as_u64().unwrap()).unwrap());
        if registered.contains(&law) {
            return Err("registered law");
        }
        assert!(ids.insert(law), "duplicate fixture id {key}");
        let predicate = field("predicate").to_owned();
        let receipt = ScopedRuleReceipt {
            rule: (law, ClauseRef::new(field("clause")).unwrap()),
            authority: Some(InstrumentRef::new(label(&format!("M0 instrument {key}")))),
            window: ValidWindow::new(bound(&row["start_ms"]), bound(&row["end_ms"])).unwrap(),
            span: links[usize::try_from(row["span"].as_u64().unwrap()).unwrap() - 1].2,
            operation: OperationScope {
                movement_kinds: vec![field("movement").into()],
                max_speed_kmh: None,
                conditions: vec![ConditionRef(label(&format!("M0 condition {predicate}")))],
            },
            conditions: vec![],
            verdict: match field("verdict") {
                "applies" => Applicability::Applies {
                    proof: PredicateReceiptRef(label(&format!("M0 proof {key}"))),
                },
                "outside" => Applicability::OutsideScope,
                why => Applicability::Unresolved {
                    missing: vec![PremiseRef::new(why).unwrap()],
                },
            },
            cut: EvidenceCutId::from_digest(label("M0 rights cut")),
        };
        assert_eq!(
            encoded(&receipt.canonical_bytes()),
            field("canonical_hex"),
            "{key}"
        );
        let address = receipt.receipt_ref();
        assert_eq!(address.0.to_string(), field("sha256"), "{key}");
        assert!(refs.insert(address));
        assert!(
            rules
                .insert(key.to_owned(), Stub { receipt, predicate })
                .is_none()
        );
    }
    assert_eq!(rules.len(), 28);
    Ok(Frozen { links, rules })
}

pub fn frozen() -> &'static Frozen {
    static FIXTURE: OnceLock<Frozen> = OnceLock::new();
    FIXTURE.get_or_init(|| {
        let archive: RegisterArchive = serde_json::from_slice(ARCHIVE).unwrap();
        let register = archive.open().unwrap();
        let ids = register
            .rows()
            .laws()
            .map(|law| law.id)
            .collect::<BTreeSet<_>>();
        assert!(!ids.is_empty());
        read(DATA, &ids).unwrap()
    })
}

pub fn stub(name: &str) -> &'static Stub {
    &frozen().rules[name]
}

#[test]
fn stub_manifest_digest_bound() {
    let set = frozen();
    // Travel on these legs runs from the larger anchor to the smaller.
    // V2 encodes both directions with ascending endpoints. These vectors
    // were calculated separately from the schema encoder.
    for (leg, length, expected) in [
        (4, 9_000_000, "0a7bebd93e61dd1afea85efd2d84ec6a"),
        (6, 28_000_000, "e66f37d516b581596b54bcf0215dba0b"),
    ] {
        let (from, to, span) = set.links[leg - 1];
        assert!(from > to);
        assert_eq!(encoded(&span.link().link.to_bytes()), expected);
        let reversed = LinkBirthKey::generated(
            SnapshotId(Sha256([65; 32])),
            to,
            from,
            leg as u64,
            Mm::ZERO,
            Mm::new(length),
        )
        .unwrap();
        assert_eq!(
            LinkIdRegistry::default().mint(&reversed).unwrap(),
            span.link().link
        );
    }
    let mut changed = DATA.to_vec();
    let n = changed.windows(8).position(|w| w == b"39000000").unwrap();
    changed[n] = b'4';
    assert_eq!(
        read(&changed, &BTreeSet::new()).err(),
        Some("manifest digest")
    );
    let occupied = BTreeSet::from([stub("ca-4b").receipt.rule.0]);
    assert_eq!(read(DATA, &occupied).err(), Some("registered law"));
    eprintln!(
        "PO-NET-17 synthetic manifest={PIN} addresses={} checked scope, cut, outcome, drift and collision",
        set.rules.len()
    );
}
