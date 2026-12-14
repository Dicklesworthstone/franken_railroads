//! Select a homogeneous revenue-eligible pool from dated reports. Unavailable
//! cars continue occupying storage and cannot be spent by the optimizer.
use super::*;
use crate::assign_car_orders::Inventory;
use frr_core::service::MechanicalDisposition;
use frr_plan_solve::{
    car_order::StockState,
    empty::{EmptyInput, roster::InitialEmptyCar},
};

pub(super) fn screen(
    reports: &[Inventory],
    graph: &mut EmptyInput,
    stock: &mut Vec<InitialEmptyCar>,
    out: &mut Resolved,
    cut: Tick,
    car_type: u32,
) -> Result<(), String> {
    let mut inventory = BTreeMap::new();
    for report in reports {
        let facts = report.facts()?;
        if !out.pool.contains(&facts.car.serial()) || inventory.insert(facts.car, facts).is_some() {
            return Err("duplicate or foreign car in pool inventory".into());
        }
    }
    let required = out
        .records
        .values()
        .map(|r| r.order.site)
        .collect::<BTreeSet<_>>();
    let mut yards = graph
        .yards
        .iter_mut()
        .map(|y| (y.yard, y))
        .collect::<BTreeMap<_, _>>();
    let mut eligible = Vec::new();
    for &row in stock.iter() {
        let reason = match inventory.get(&row.car) {
            None => "unreported",
            Some(r) if r.reported_at > cut => "unreported",
            Some(r) if r.yard != row.yard => {
                return Err("inventory yard differs from pool yard".into());
            }
            Some(r) if r.available_at > cut => "not_available",
            Some(r) if r.stock != StockState::EmptyAvailable => "not_free_empty",
            Some(r) if r.mechanical != MechanicalDisposition::InService => "mechanical",
            Some(r) if r.car_type != car_type => "car_type",
            Some(r) if !required.iter().all(|site| r.may_serve.contains(site)) => "site_permission",
            Some(_) => {
                eligible.push(row);
                continue;
            }
        };
        let yard = yards.get_mut(&row.yard).ok_or("unknown pool yard")?;
        yard.initial_cars = yard
            .initial_cars
            .checked_sub(1)
            .ok_or("missing initial stock")?;
        yard.storage_capacity = yard
            .storage_capacity
            .checked_sub(1)
            .ok_or("unavailable stock exceeds yard storage")?;
        out.events.push((
            cut,
            json!({"kind":"empty_excluded","car":row.car.serial().to_string(),
            "yard":row.yard.get(),"reason":reason}),
        ));
    }
    *stock = eligible;
    Ok(())
}
