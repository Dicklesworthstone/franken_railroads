//! BDX-0020. The answer files are read only by assertions. The reducers
//! see the trace, a pinned Gauge recipe and the publication segment.
use crate::common::{MemoryEvidenceReader, base_leaf_request, make_record_stamp};
use frr_claim::{
    claim::{Claim, lookup_row_by_name},
    clock::{ClockStamp, Validity},
    provenance::Provenance,
    reduce::{Contribution, CountedKey, DisjointnessWitness, Quantity, RecipeBody, recipe_digest},
    scope::*,
    value::ClaimValue,
};
use frr_core::{
    ContentHash,
    ids::{EvidenceCutId, UnitRef},
    quantity::Rational,
    refusal::{Refusal, RefusalCode},
    time::SourceArtifactRef,
};
#[path = "../../../../fixtures/gauge/recipes/segment.rs"]
mod segment;
pub use segment::Segment;
use serde::{Deserialize, de::DeserializeOwned};

#[derive(Debug, Clone, Copy)]
pub struct Files {
    pub name: &'static str,
    recipe: &'static str,
    segment: &'static str,
    trace: &'static str,
    pub contributions: &'static str,
    pub expected: &'static str,
    capture: &'static str,
}

// A missing case or oracle is a compile failure, even with a test filter.
macro_rules! pack {
    ($dir:literal) => {
        Files {
            name: $dir,
            recipe: include_str!(concat!(
                "../../../../fixtures/gauge/recipes/",
                $dir,
                "/recipe.toml"
            )),
            segment: include_str!(concat!(
                "../../../../fixtures/gauge/recipes/",
                $dir,
                "/segment.toml"
            )),
            trace: include_str!(concat!(
                "../../../../fixtures/gauge/recipes/",
                $dir,
                "/trace.jsonl"
            )),
            contributions: include_str!(concat!(
                "../../../../fixtures/gauge/recipes/",
                $dir,
                "/contributions.toml"
            )),
            expected: include_str!(concat!(
                "../../../../fixtures/gauge/recipes/",
                $dir,
                "/expected.toml"
            )),
            capture: include_str!(concat!(
                "../../../../fixtures/gauge/recipes/",
                $dir,
                "/capture.toml"
            )),
        }
    };
}

pub const UP: Files = pack!("up-ep724-dwell");
pub const TONNES: Files = pack!("statcan-23-10-0216-tonnes");
pub const CARS: Files = pack!("statcan-23-10-0216-cars");
pub const ANNUAL: Files = pack!("attrapi-annual-2025-record");
pub const MONTH: Files = pack!("attrapi-monthly-perimeter");
pub const ALL: [Files; 5] = [UP, TONNES, CARS, ANNUAL, MONTH];

pub fn hash(label: &str) -> ContentHash {
    ContentHash::hash(label.as_bytes())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    version: u32,
    platform: String,
    command: String,
    oracle: String,
    captured_by: String,
    date: String,
    audience: String,
    source: String,
    licence: String,
    independence: String,
    inputs_blake3: ContentHash,
    outputs_blake3: ContentHash,
}

pub fn framed(parts: &[&str]) -> ContentHash {
    let mut bytes = Vec::new();
    for part in parts {
        bytes.extend_from_slice(&(part.len() as u64).to_be_bytes());
        bytes.extend_from_slice(part.as_bytes());
    }
    ContentHash::hash(&bytes)
}

impl Files {
    pub fn body(self) -> RecipeBody {
        let body: RecipeBody = toml::from_str(self.recipe).unwrap();
        assert_eq!(
            recipe_digest(&body),
            self.segment().recipe,
            "recipe drift in {}",
            self.name
        );
        body
    }
    pub fn segment(self) -> Segment {
        toml::from_str(self.segment).unwrap()
    }
    pub fn rows<T: DeserializeOwned>(self) -> Vec<T> {
        self.trace
            .lines()
            .enumerate()
            .map(|(n, s)| {
                serde_json::from_str(s)
                    .map_err(|e| format!("{} trace line {} {e}", self.name, n + 1))
                    .expect("invalid reporting-population fixture")
            })
            .collect()
    }

    pub fn audit(self) -> ContentHash {
        let segment = self.segment();
        assert!(
            !segment.series.is_empty()
                && !segment.definition_version.is_empty()
                && !segment.period.is_empty()
        );
        assert_eq!(
            segment.predecessor_key.as_deref().map(hash),
            segment.predecessor
        );
        if self.name == ANNUAL.name {
            // SICT's national publication is not the monthly open-data release.
            assert_eq!(
                segment.source_label.as_deref(),
                Some("SICT Anuario Estadístico 2025, p. 83")
            );
            assert!(segment.source.is_none());
        } else {
            let pin = &segment;
            assert!(pin.source.is_some());
            assert!(segment.source_label.is_none());
            assert_eq!(pin.recipe, recipe_digest(&self.body()));
            assert!(pin.continuity.is_none());
        }
        let _: toml::Table = toml::from_str(self.contributions).unwrap();
        let _: toml::Table = toml::from_str(self.expected).unwrap();
        assert!(!self.rows::<serde_json::Value>().is_empty());
        let c: Capture = toml::from_str(self.capture).unwrap();
        assert_eq!(c.version, 1);
        assert_eq!(c.audience, "public");
        assert_eq!(c.oracle, "hand computation in contributions.toml");
        assert_eq!(c.command, "none");
        assert_eq!(c.platform, "independent paper arithmetic");
        assert_eq!(c.captured_by, "PeachOrchid");
        assert_eq!(c.date, "2026-12-25");
        assert!(!c.source.is_empty() && !c.licence.is_empty() && !c.source.contains("frr"));
        assert!(c.independence.contains("No simulator output"));
        assert_eq!(
            framed(&[self.recipe, self.segment, self.trace]),
            c.inputs_blake3
        );
        assert_eq!(
            framed(&[self.contributions, self.expected]),
            c.outputs_blake3
        );
        let address = recipe_digest(&self.body());
        let dir = framed(&[
            self.recipe,
            self.segment,
            self.trace,
            self.contributions,
            self.expected,
            self.capture,
        ]);
        eprintln!("{} recipe={address} directory={dir}", self.name);
        address
    }

    // The production Claim holds the concrete cell's value, period, source,
    // vintage, units and support. Refused reductions never consume the leaf.
    pub fn cell(self, label: &str, measure: &str, value: i64, population: PopulationRef) -> Cell {
        let segment = self.segment();
        // HYPOTHESIS. Synthetic admission at 2026-12-25 00:00 UTC. The
        // target period comes from the segment. No instrument, release
        // time or empirical lag witness is implied by the capture.
        let record = make_record_stamp(1_798_156_800_000, 51);
        // A single open producer session reads the five independent cuts.
        let (mut reader, _, _, access, _) = MemoryEvidenceReader::standard();
        let src = SourceArtifactRef::from_digest(hash(self.trace));
        let cut = EvidenceCutId::from_digest(framed(&["cut", self.segment, self.trace]));
        let used = ReadSetRef::from_digest(framed(&["used", self.trace]));
        let anchor = record.committed_at();
        reader
            .cut_anchors
            .insert(cut, (anchor, record.first_known_at()));
        reader.anchor_times.insert(anchor, record.first_known_at());
        reader.cuts.insert(cut, [src.digest()].into());
        reader.read_sets.insert(used, [src.digest()].into());
        reader
            .read_sets
            .insert(access, ALL.map(|p| hash(p.trace)).into());
        reader.recomputed_digests.insert(src, src.digest());
        let estimand = EstimandRef::from_digest(framed(&[&segment.series, label, measure]));
        reader.estimand_abouts.insert(estimand, About::Record);
        let support = Support::new(
            SpatialSupport::Aggregate(AggregateRef::from_digest(
                self.body().reporter_perimeter.digest(),
            )),
            PeriodRef::from_digest(hash(&segment.period)),
            population,
        );
        let mut req = base_leaf_request(cut, used, access, src);
        req.clocks = ClockStamp::new(Validity::Unknown, record, None, None);
        req.scope = ScopeKey::new(
            estimand,
            support,
            VintageRef::from_digest(hash(self.segment)),
            RoleBinding::NotEvidenceForFitOrScore,
        );
        req.class = if self.name == ANNUAL.name {
            EvidenceClass::Reported
        } else {
            EvidenceClass::Synthetic
        };
        req.colour = EvidenceColour::Unrated;
        req.value = ClaimValue::Exact(value);
        req.unit = UnitRef::from_digest(hash(measure));
        let measure_ref = MeasureRef::from_digest(hash(measure));
        req.additivity = Additivity::Extensive {
            measure: measure_ref,
        };
        req.provenance = Provenance::new(
            vec![],
            vec![src],
            Some(RecipeRef::from_digest(segment.recipe)),
            cut,
            used,
            access,
            vec![],
        );
        let leaf = Claim::source_leaf(req, &reader).unwrap();
        let part = Contribution {
            claim: leaf.id(),
            support: *leaf.scope().support(),
            value: Quantity::new(
                Rational::from_integer(i128::from(value)),
                leaf.unit(),
                measure_ref,
            ),
            counted_key: Some(CountedKey(framed(&[&segment.series, label, measure]))),
            component: Some(ComponentRef::from_digest(hash(label))),
        };
        Cell { leaf, part }
    }
}

pub struct Cell {
    pub leaf: Claim<i64>,
    pub part: Contribution,
}

pub fn ratio([n, d]: [i64; 2]) -> Rational {
    Rational::new(n.into(), d.try_into().unwrap()).unwrap()
}

pub fn certified(body: &RecipeBody, parts: &[Contribution], basis: &str) -> DisjointnessWitness {
    DisjointnessWitness::Certified {
        witness: WitnessRef::from_digest(hash(basis)),
        disjoint_claims: parts.iter().map(|p| p.claim).collect(),
        recipe: Some(body.clone()),
    }
}

pub fn check_rc(err: &Refusal, code: u16, row: &str) {
    let expected = lookup_row_by_name(row).expect("registered refusal");
    assert_eq!(
        RefusalCode::from_registered(code),
        Some(expected.code),
        "{row}"
    );
    assert_eq!(err.code, expected.code, "{err:?}");
    assert_eq!(err.exit.0, 3);
    eprintln!("{row} refused with {code} via {:?}", err.binding_rule);
}
