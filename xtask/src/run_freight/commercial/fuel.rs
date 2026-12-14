//! Value committed fuel stock movements once. External purchases open supplier
//! payables; tank transfers and consumption never imply a cash payment.

use super::*;
use frr_kernel::movement::fuel::FuelEventKind;
use frr_ledger::fuel::{
    CostCentreRule, FuelContext, FuelFact, FuelLocation, FuelSite, OpeningLot, SupplyPrice,
    fuel_fold,
};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Terms {
    #[serde(default)]
    opening_values: Vec<OpeningValue>,
    #[serde(default)]
    supplies: Vec<Price>,
    #[serde(default)]
    cost_centres: Vec<CostCentre>,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Location {
    Pad { id: u32 },
    Locomotive { id: u64 },
}

impl Location {
    fn bind(self) -> Result<FuelLocation, String> {
        Ok(match self {
            Self::Pad { id } => FuelLocation::Pad(id),
            Self::Locomotive { id } => FuelLocation::Locomotive(physical::key(7, id)?),
        })
    }
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct OpeningValue {
    location: Location,
    total_cents: Option<u64>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Price {
    id: u64,
    supplier: String,
    total_cents: Option<u64>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct CostCentre {
    unit: u32,
    cost_centre: String,
}

pub(super) struct Valuation {
    pub report: Value,
    pub cost_cents: Option<i64>,
    pub complete: bool,
    pub pending: bool,
}

impl Terms {
    pub(super) fn recognize(
        &self,
        carrier: RailroadId,
        actual: Option<&crate::run_freight::fuel::View>,
        period_ends: &[Tick],
        until: Tick,
        recognized: &mut Vec<Recognition>,
    ) -> Result<Valuation, String> {
        let actual =
            actual.ok_or("fuel pricing requires executed named-locomotive fuel quantities")?;
        // This finite card represents one company's inventory. A host pool
        // must not silently become a tenant's operating expense or payable.
        if actual.carriers != BTreeSet::from([carrier]) {
            return Err(
                "commercial fuel inventory must use its carrier's named locomotive pool".into(),
            );
        }
        let mut opening = BTreeMap::new();
        for row in &actual.plan.pads {
            if opening
                .insert(FuelLocation::Pad(row.id), row.opening_ml)
                .is_some()
            {
                return Err("duplicate opening fuel pad".into());
            }
        }
        for row in &actual.plan.tanks {
            if opening
                .insert(FuelLocation::Locomotive(row.locomotive), row.opening_ml)
                .is_some()
            {
                return Err("duplicate opening locomotive tank".into());
            }
        }
        let mut prices = BTreeMap::new();
        for row in &self.opening_values {
            let location = row.location.bind()?;
            let quantity = opening
                .get(&location)
                .ok_or("opening fuel price names an unknown physical location")?;
            if *quantity == 0 && row.total_cents.is_some_and(|cents| cents != 0) {
                return Err("an empty opening fuel location cannot carry a nonzero value".into());
            }
            if prices.insert(location, row.total_cents).is_some() {
                return Err("opening fuel price repeats a physical location".into());
            }
        }
        let opening_at = Tick::new(0);
        let mut lots = Vec::new();
        for (&location, &millilitres) in &opening {
            if millilitres == 0 {
                continue;
            }
            let (id, target) = match location {
                FuelLocation::Pad(id) => (
                    format!("opening:pad:{id}"),
                    physical::key(4, u64::from(id) + 1)?,
                ),
                FuelLocation::Locomotive(locomotive) => (
                    format!("opening:locomotive:{}", locomotive.serial()),
                    locomotive,
                ),
            };
            lots.push(OpeningLot {
                id,
                location,
                millilitres,
                total_cents: prices.get(&location).copied().flatten(),
                // Authored opening provenance, not a fabricated acquisition
                // in the kernel journal. No supplier payable opens for it.
                acquired_by: EventKey {
                    t: opening_at,
                    round: 0,
                    phase: Phase::Exogenous,
                    target,
                    origin: target,
                    oseq: 0,
                },
            });
        }
        let declared_supplies: BTreeSet<_> =
            actual.plan.supplies.iter().map(|row| row.id).collect();
        let mut priced_supplies = BTreeSet::new();
        let supplies = self
            .supplies
            .iter()
            .map(|row| {
                if !declared_supplies.contains(&row.id) || !priced_supplies.insert(row.id) {
                    return Err("fuel price names an unknown or repeated supply receipt".to_owned());
                }
                Ok(SupplyPrice {
                    receipt: row.id.to_string(),
                    supplier: row.supplier.clone(),
                    total_cents: row.total_cents,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let facts = actual
            .events
            .iter()
            .map(|event| match &event.kind {
                FuelEventKind::Acquired {
                    supply,
                    pad,
                    millilitres,
                } => FuelFact::Acquired {
                    id: supply.to_string(),
                    pad: *pad,
                    millilitres: *millilitres,
                    committed_by: event.committed_by,
                },
                FuelEventKind::Refuelled {
                    refuel,
                    pad,
                    locomotive,
                    millilitres,
                } => FuelFact::Refuelled {
                    id: refuel.to_string(),
                    pad: *pad,
                    locomotive: *locomotive,
                    millilitres: *millilitres,
                    committed_by: event.committed_by,
                },
                FuelEventKind::Consumed {
                    locomotive,
                    train,
                    unit,
                    interval,
                    millilitres,
                    light_engine,
                    ..
                } => FuelFact::Consumed {
                    locomotive: *locomotive,
                    // Light-engine work retains its physical train identity in
                    // replay, but its cost needs an explicit site cost centre.
                    train: (!*light_engine).then_some(*train),
                    site: FuelSite::OnLine(unit.get()),
                    from: interval.start,
                    to: interval.end,
                    millilitres: *millilitres,
                    committed_by: event.committed_by,
                },
            })
            .collect::<Vec<_>>();
        let context = FuelContext {
            opening_at,
            locations: opening.keys().copied().collect(),
            period_ends: period_ends.to_vec(),
            cost_centres: self
                .cost_centres
                .iter()
                .map(|row| CostCentreRule {
                    site: FuelSite::OnLine(row.unit),
                    cost_centre: row.cost_centre.clone(),
                })
                .collect(),
        };
        let fold = fuel_fold(&lots, &supplies, &facts, &context, until)
            .map_err(|error| format!("fuel inventory valuation: {error}"))?;
        let closing: BTreeMap<_, _> = fold
            .stocks
            .iter()
            .map(|row| (row.location, row.value.millilitres))
            .collect();
        for row in &actual.state.pads {
            if closing
                .get(&FuelLocation::Pad(row.id))
                .copied()
                .unwrap_or(0)
                != row.millilitres
            {
                return Err("valued pad inventory differs from committed physical stock".into());
            }
        }
        for row in &actual.state.tanks {
            if closing
                .get(&FuelLocation::Locomotive(row.locomotive))
                .copied()
                .unwrap_or(0)
                != row.millilitres
            {
                return Err(
                    "valued locomotive inventory differs from committed physical stock".into(),
                );
            }
        }
        recognized.extend(fold.payables.iter().cloned());
        let mut report = serde_json::to_value(&fold).map_err(|error| error.to_string())?;
        report["scope"] = json!("named_fleet_inventory_and_powered_head_traversal");
        report["basis"] = json!("authored_synthetic_usd_fifo_cumulative_floor");
        report["unmodeled_activity"] = actual.report["unmodeled_activity"].clone();
        report["pending"] = json!(actual.pending);
        Ok(Valuation {
            report,
            cost_cents: fold.totals.consumed.total_cents,
            complete: fold.complete,
            pending: actual.pending,
        })
    }
}
