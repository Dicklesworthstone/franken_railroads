//! Loader for the synthetic v1 yard documents used by Shortline and the
//! terminal battery. Durations are constant or inclusive endpoint pairs for
//! a synthetic uniform quantile curve. No measured evidence is inferred.
use super::*;
use frr_core::rng::{QUANTILE_KNOTS, QuantizerId};
use serde::Deserialize;

const FLAT: &str = include_str!("../../../fixtures/yard/fx-flat-1.toml");
const HUMP: &str = include_str!("../../../fixtures/yard/fx-hump-1.toml");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixtureYard {
    pub name: String,
    pub spec: YardSpec,
    pub digest: Blake3,
    pub jobs_by_shift: [u8; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    schema_version: u16,
    id: String,
    kind: YardKind,
    complex: u32,
    basis: YardDataBasis,
    colour: String,
    jobs_by_shift: [u8; 3],
    receiving: Vec<TrackSpec>,
    bowl: Vec<TrackSpec>,
    departure: Vec<TrackSpec>,
    interchange: Vec<TrackSpec>,
    staging: Vec<TrackSpec>,
    rip: Vec<TrackSpec>,
    leads: Vec<LeadSpec>,
    servers: Vec<Pool>,
    sort: Sort,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pool {
    role: ServerRole,
    count_by_shift: [u8; 3],
    service_ms: Service,
}

#[derive(Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum Sort {
    Hump {
        per_car_ms: Service,
        push_engines: u8,
        trim_leads: u8,
    },
    Flat {
        leads: u8,
        per_cut: Times,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Times {
    cars: Vec<u16>,
    cuts: Vec<u16>,
    cells_ms: Vec<Vec<Service>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Service {
    Fixed(i64),
    Uniform([i64; 2]),
}

impl Service {
    fn table(self) -> Result<IntQuantileTable, SpecFault> {
        let [lo, hi] = match self {
            Self::Fixed(ms) => [ms, ms],
            Self::Uniform(range) => range,
        };
        if lo <= 0 || lo > hi {
            return Err(SpecFault::ServiceTime);
        }
        let knots = (0..QUANTILE_KNOTS)
            .map(|i| {
                let offset = i128::from(hi - lo) * i as i128 / (QUANTILE_KNOTS - 1) as i128;
                lo + offset as i64
            })
            .collect::<Box<[_]>>();
        let interp = QuantizerId::LINEAR_4097_FLOOR;
        let digest =
            IntQuantileTable::content_digest(&knots, interp).map_err(|_| SpecFault::ServiceTime)?;
        IntQuantileTable::new(knots, interp, digest).map_err(|_| SpecFault::ServiceTime)
    }
}

impl Sort {
    fn compile(self) -> Result<SortSpec, SpecFault> {
        Ok(match self {
            Self::Hump {
                per_car_ms,
                push_engines,
                trim_leads,
            } => SortSpec::Hump {
                per_car: per_car_ms.table()?,
                push_engines,
                trim_leads,
            },
            Self::Flat { leads, per_cut } => {
                let Times {
                    cars,
                    cuts,
                    cells_ms,
                } = per_cut;
                if cells_ms.len() != cars.len()
                    || cells_ms.iter().any(|row| row.len() != cuts.len())
                {
                    return Err(SpecFault::CutTable);
                }
                let cells = cells_ms
                    .into_iter()
                    .flatten()
                    .map(Service::table)
                    .collect::<Result<_, _>>()?;
                SortSpec::Flat {
                    leads,
                    per_cut: CutTimeTable::new(cars, cuts, cells)?,
                }
            }
        })
    }
}

impl FixtureYard {
    pub fn flat(id: YardId, plan: BlockToTrackPlanRef) -> Result<Self, SpecFault> {
        Self::parse(FLAT, id, plan)
    }

    pub fn hump(id: YardId, plan: BlockToTrackPlanRef) -> Result<Self, SpecFault> {
        Self::parse(HUMP, id, plan)
    }

    /// The caller supplies the scenario-local yard ID and the operating plan.
    /// The digest pins the original document, including the flat v1 spelling
    /// of the synthetic origin in the colour field.
    pub fn parse(text: &str, id: YardId, plan: BlockToTrackPlanRef) -> Result<Self, SpecFault> {
        let doc: Document = toml::from_str(text).map_err(|e| SpecFault::Document(e.to_string()))?;
        if doc.schema_version != 1
            || doc.basis != YardDataBasis::Synthetic
            || !matches!(
                (doc.id.as_str(), doc.kind, doc.colour.as_str()),
                ("fx-flat-1", YardKind::Flat, "Synthetic" | "Unrated")
                    | ("fx-hump-1", YardKind::Hump, "Unrated")
            )
        {
            return Err(SpecFault::FixtureIdentity);
        }
        let servers = doc
            .servers
            .into_iter()
            .map(|s| {
                Ok(ServerPool {
                    role: s.role,
                    count_by_shift: s.count_by_shift,
                    service: s.service_ms.table()?,
                })
            })
            .collect::<Result<_, SpecFault>>()?;
        let spec = YardSpec {
            id,
            plan,
            kind: doc.kind,
            complex: TerminalComplexId(doc.complex),
            receiving: doc.receiving,
            bowl: doc.bowl,
            departure: doc.departure,
            interchange: doc.interchange,
            staging: doc.staging,
            rip: doc.rip,
            sort: doc.sort.compile()?,
            servers,
            leads: doc.leads,
            basis: doc.basis,
            colour: EvidenceColour::Unrated,
        };
        spec.validate()?;
        Ok(Self {
            name: doc.id,
            spec,
            digest: Blake3::hash(text.as_bytes()),
            jobs_by_shift: doc.jobs_by_shift,
        })
    }
}

#[cfg(test)]
pub(crate) mod test_support;
