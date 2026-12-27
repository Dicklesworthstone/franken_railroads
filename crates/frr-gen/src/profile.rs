//! Synthetic Shortline-1 spine alignment (§14.4). The reference chainage starts
//! where the yard lead meets the main and ends at the interchange lead. Both
//! terminal leads are level. The datum and profile are local to this world.
use frr_core::{
    ContentHash,
    key::{Sha256, SnapshotId},
    quantity::{Mm, Rational},
};
use frr_net_schema::{
    AnchorId, CorrelatedError, GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef,
    Measure, MethodCardId, ProfileSupport, RailProfile, SchemaError, SpanRef, Step,
    StructureInterval, StructureIntervalRef, StructureKind, TimeBound, TrackSlot, ValidWindow,
    VerticalDatum,
};
use serde::Deserialize;
use sha2::{Digest, Sha256 as Sha256Hasher};

pub(crate) const CARD: &str = include_str!("../cards/profile-sl1-v1.toml");
const CARD_SHA256: &str = "09d62fdf01bedb4d1b284bf7f90b6ddd402c47477ed3d66ad59a741d83343ead";
const LENGTH_MM: u64 = 60 * super::MILE_MM;
const CELL_MM: u64 = 100_000;

#[derive(Debug, PartialEq, Eq)]
pub enum ProfileError {
    CardMismatch,
    InvalidCard,
    OutsideSpine { chainage_mm: u64 },
    Schema(SchemaError),
}

impl std::fmt::Display for ProfileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CardMismatch => {
                f.write_str("RC-540: card binding mismatch for profile:sl1-synthetic/v1")
            }
            Self::InvalidCard => f.write_str("invalid Shortline-1 alignment card"),
            Self::OutsideSpine { chainage_mm } => {
                write!(f, "chainage {chainage_mm} mm exceeds the Shortline-1 spine")
            }
            Self::Schema(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for ProfileError {}
impl From<SchemaError> for ProfileError {
    fn from(error: SchemaError) -> Self {
        Self::Schema(error)
    }
}

#[derive(Deserialize)]
struct Card {
    bridge_mm: [u64; 2],
    knots: Vec<Knot>,
}

// Wire tuple is (chainage mm, rail mm, terrain mm, outgoing radius m).
#[derive(Deserialize, Clone, Copy)]
struct Knot(u64, i32, i32, u32);

#[derive(Debug, PartialEq, Eq)]
pub struct ProfileSample {
    pub rail_mm: Rational,
    pub terrain_mm: Rational,
    /// Grade toward increasing chainage, in parts per million.
    pub grade_ppm: i32,
    /// None denotes tangent track.
    pub curve_radius_m: Option<u32>,
}

pub struct ShortlineProfile {
    record: RailProfile,
    knots: Vec<Knot>,
    grades: Vec<i32>,
}

impl ShortlineProfile {
    pub fn load() -> Result<Self, ProfileError> {
        Self::from_card_bytes(CARD)
    }

    pub fn from_card_bytes(bytes: &str) -> Result<Self, ProfileError> {
        let sha = Sha256Hasher::digest(bytes.as_bytes());
        if !crate::card::binding_matches(
            "profile:sl1-synthetic/v1",
            format!("{sha:x}") == CARD_SHA256,
        ) {
            return Err(ProfileError::CardMismatch);
        }
        let card: Card = toml::from_str(bytes).map_err(|_| ProfileError::InvalidCard)?;
        let knots = card.knots;
        if knots.first().map(|k| k.0) != Some(0) || knots.last().map(|k| k.0) != Some(LENGTH_MM) {
            return Err(ProfileError::InvalidCard);
        }
        let mut grades = Vec::with_capacity(knots.len() - 1);
        let mut elevations = b"frr.gen.shortline-elevations.v1\0".to_vec();
        for k in &knots {
            elevations.extend_from_slice(&k.0.to_be_bytes());
            elevations.extend_from_slice(&k.1.to_be_bytes());
        }
        let mut grade_bytes = b"frr.gen.shortline-grades.v1\0".to_vec();
        for pair in knots.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if b.0 <= a.0 || !a.0.is_multiple_of(CELL_MM) {
                return Err(ProfileError::InvalidCard);
            }
            let rise = (i128::from(b.1) - i128::from(a.1)) * 1_000_000;
            let run = i128::from(b.0 - a.0);
            if rise % run != 0 {
                return Err(ProfileError::InvalidCard);
            }
            let grade = i32::try_from(rise / run).map_err(|_| ProfileError::InvalidCard)?;
            grades.push(grade);
            grade_bytes.extend_from_slice(&a.0.to_be_bytes());
            grade_bytes.extend_from_slice(&b.0.to_be_bytes());
            grade_bytes.extend_from_slice(&grade.to_be_bytes());
        }

        // The single reference span is the card's macro spine, independent of
        // seed-specific meso segmentation. No meso link ID is repurposed.
        let release = SnapshotId(Sha256(sha.into()));
        let birth = LinkBirthKey::generated(
            release,
            AnchorId::new(1),
            AnchorId::new(2),
            0,
            Mm::ZERO,
            Mm::new(LENGTH_MM),
        )?;
        let source = ContentHash::hash(bytes.as_bytes());
        let link = LinkVersionRef {
            link: LinkIdRegistry::default().mint(&birth)?,
            geometry_version: GeometryVersionId::new(source),
        };
        let span = SpanRef::linear(link, Mm::ZERO, Mm::new(LENGTH_MM), TrackSlot::Corridor)?;
        let [start, end] = card.bridge_mm;
        let at = |mm| Measure::Linear { s: Mm::new(mm) };
        let bridge = StructureInterval {
            key: StructureIntervalRef::new(span, at(start), at(end))?,
            kind: StructureKind::Bridge,
            asset: None,
            evidence: vec![],
            constraint: Some(source),
        };
        let ground = ProfileSupport::AtGrade {
            alignment_tol_mm: 0,
        };
        let record = RailProfile {
            span,
            valid: ValidWindow::from_raw_bounds(TimeBound::Open, TimeBound::Open),
            datum: VerticalDatum::Other("shortline-synthetic/v1".into()),
            support: vec![
                Step::new(at(0), at(start), ground.clone())?,
                Step::new(
                    at(start),
                    at(end),
                    ProfileSupport::Structure(Box::new(bridge)),
                )?,
                Step::new(at(end), at(LENGTH_MM), ground)?,
            ],
            method: MethodCardId::from_digest(source),
            smoothing_m: 0,
            error: CorrelatedError {
                sd_mm: 0,
                correlation_length_m: 0,
            },
            elevations: ContentHash::hash(&elevations),
            grade: ContentHash::hash(&grade_bytes),
            inputs: vec![release],
        };
        Ok(Self {
            knots,
            grades,
            record,
        })
    }

    pub fn rail_profile(&self) -> &RailProfile {
        &self.record
    }

    pub fn length_mm(&self) -> u64 {
        LENGTH_MM
    }

    /// Changes of horizontal curvature on the pinned spine, independent of
    /// terrain and grade knots that do not alter clearance geometry.
    pub(crate) fn curve_changes(&self) -> impl Iterator<Item = u64> + '_ {
        self.knots
            .windows(2)
            .filter(|p| p[0].3 != p[1].3)
            .map(|p| p[1].0)
    }

    fn section(&self, mm: u64) -> Result<usize, ProfileError> {
        if mm > LENGTH_MM {
            return Err(ProfileError::OutsideSpine { chainage_mm: mm });
        }
        // At the terminal endpoint report the last incoming section.
        Ok(self
            .knots
            .partition_point(|k| k.0 <= mm)
            .min(self.grades.len())
            - 1)
    }

    /// Linear interpolation of exact rail and terrain heights. At an interior
    /// knot the reported grade and curve describe the outgoing section.
    pub fn sample(&self, chainage_mm: u64) -> Result<ProfileSample, ProfileError> {
        let i = self.section(chainage_mm)?;
        let (a, b) = (self.knots[i], self.knots[i + 1]);
        let interpolate = |h0: i32, h1: i32| {
            let delta = i128::from(h1) - i128::from(h0);
            let run = b.0 - a.0;
            Rational::new(
                i128::from(h0) * i128::from(run) + delta * i128::from(chainage_mm - a.0),
                u128::from(run),
            )
            .expect("validated section has positive length")
        };
        Ok(ProfileSample {
            rail_mm: interpolate(a.1, b.1),
            terrain_mm: interpolate(a.2, b.2),
            grade_ppm: self.grades[i],
            curve_radius_m: (a.3 != 0).then_some(a.3),
        })
    }

    /// Largest uphill grade touched over positive distance in the direction
    /// from `from_mm` to `to_mm`. A level or downhill-only trip returns zero.
    pub fn max_uphill_grade_ppm(&self, from_mm: u64, to_mm: u64) -> Result<i32, ProfileError> {
        self.section(from_mm)?;
        self.section(to_mm)?;
        if from_mm == to_mm {
            return Ok(0);
        }
        let (lo, hi) = (from_mm.min(to_mm), from_mm.max(to_mm));
        let section_grades = &self.grades[self.section(lo)?..=self.section(hi - 1)?];
        Ok(section_grades
            .iter()
            .map(|&g| if to_mm > from_mm { g } else { -g })
            .max()
            .unwrap_or(0)
            .max(0))
    }
}
