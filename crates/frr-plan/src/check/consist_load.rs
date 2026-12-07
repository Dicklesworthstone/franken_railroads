//! Combined occupancy of dated movement slots by exchangeable car pools (§16.5).
use std::{collections::BTreeMap, num::NonZeroU64};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarSize {
    pub length_mm: NonZeroU64,
    pub gross_kg: NonZeroU64,
}

/// Three simultaneous limits on one dated movement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Load {
    pub cars: u32,
    pub length_mm: u64,
    pub gross_kg: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadFault {
    UnknownSlot(u64),
    UnknownPool(u64),
    Exceeded { slot: u64, pool: u64 },
}

/// Independently accumulate the returned car counts against the original
/// limits. No residual capacity or proposed aggregate is trusted.
pub fn check_loads(
    capacities: &BTreeMap<u64, Load>,
    cars: &BTreeMap<u64, CarSize>,
    allocations: impl IntoIterator<Item = (u64, u64, u32)>, // (pool, slot, count)
) -> Result<BTreeMap<u64, Load>, LoadFault> {
    let mut used: BTreeMap<_, _> = capacities.keys().map(|&id| (id, Load::default())).collect();
    for (pool, slot, count) in allocations {
        let size = cars.get(&pool).ok_or(LoadFault::UnknownPool(pool))?;
        let current = used.get_mut(&slot).ok_or(LoadFault::UnknownSlot(slot))?;
        let cap = capacities[&slot];
        let n = u64::from(current.cars) + u64::from(count);
        let length =
            u128::from(current.length_mm) + u128::from(count) * u128::from(size.length_mm.get());
        let mass =
            u128::from(current.gross_kg) + u128::from(count) * u128::from(size.gross_kg.get());
        if n > u64::from(cap.cars)
            || length > u128::from(cap.length_mm)
            || mass > u128::from(cap.gross_kg)
        {
            return Err(LoadFault::Exceeded { slot, pool });
        }
        *current = Load {
            cars: n as u32,
            length_mm: length as u64,
            gross_kg: mass as u64,
        };
    }
    Ok(used)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cars_that_fit_by_count_can_exceed_length_or_mass_across_pools() {
        for (mm, kg, max_kg) in [(13, 1, 2), (14, u64::MAX, u64::MAX)] {
            let size = CarSize {
                length_mm: NonZeroU64::new(7).unwrap(),
                gross_kg: NonZeroU64::new(kg).unwrap(),
            };
            let cars = BTreeMap::from([(1, size), (2, size)]);
            let capacity = BTreeMap::from([(
                3,
                Load {
                    cars: 2,
                    length_mm: mm,
                    gross_kg: max_kg,
                },
            )]);
            let result = check_loads(&capacity, &cars, [(1, 3, 1), (2, 3, 1)]);
            assert_eq!(result, Err(LoadFault::Exceeded { slot: 3, pool: 2 }));
        }
    }
}
