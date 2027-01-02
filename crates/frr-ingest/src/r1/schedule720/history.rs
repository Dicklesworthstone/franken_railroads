//! Apply the 720 population and history rules to one segment. A filing
//! alone names the carried category, not its longitudinal evidence.

use super::{Category, ParseRefusal, refusal};
use crate::r1::{OperatingClass, operating::overflow};
use frr_core::quantity::Rational;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum History {
    Carried {
        years: u16,
    },
    Reclassified {
        as_of: i32,
    },
    /// There is no defensible estimate of the previous category.
    UnsupportedField,
    /// No freight-density test applies, e.g. a switching track.
    NotApplicable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    Freight,
    WayOrYardSwitching,
    PassengerOnly,
    PotentialAbandonment,
}

#[derive(Debug, Clone, Copy)]
pub struct AnnualTraffic {
    pub year: i32,
    pub route_miles: Rational,
    /// Include all parallel tracks, passing tracks, turnouts and crossovers.
    pub track_miles: Rational,
    pub freight_million_gtm: Rational,
    pub passenger_million_gtm: Rational,
    /// Service may exist without a positive filed passenger tonnage.
    pub passenger_service: bool,
}

impl AnnualTraffic {
    fn validate(self) -> Result<(), ParseRefusal> {
        if self.route_miles.num < 0
            || self.track_miles.num <= 0
            || self
                .route_miles
                .checked_cmp(self.track_miles)
                .map_err(|_| overflow())?
                .is_gt()
            || self.freight_million_gtm.num < 0
            || self.passenger_million_gtm.num < 0
            || (!self.passenger_service && self.passenger_million_gtm.num != 0)
        {
            return Err(refusal(None, "720: inconsistent mileage or traffic"));
        }
        Ok(())
    }
    /// Freight only. Do not round before testing a boundary.
    pub fn density_band(self) -> Result<Category, ParseRefusal> {
        self.validate()?;
        let density = self
            .freight_million_gtm
            .checked_div(self.track_miles)
            .map_err(|_| overflow())?;
        for (floor, band) in [(20, Category::A), (5, Category::B), (1, Category::C)] {
            if !density
                .checked_cmp(Rational::from_integer(floor))
                .map_err(|_| overflow())?
                .is_lt()
            {
                return Ok(band);
            }
        }
        Ok(Category::D)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Prior {
    pub category: Category,
    pub years: u16,
    pub traffic: AnnualTraffic,
}

#[derive(Debug, Clone, Copy)]
pub struct Segment {
    pub class: OperatingClass,
    pub maintained_by_respondent: bool,
    pub use_kind: Use,
    pub current: AnnualTraffic,
    pub previous: Option<Prior>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assignment {
    OutsideScope,
    /// F is a report overlay for mixed use. It does not add those
    /// track miles a second time to the A–E total.
    Included {
        primary: Option<Category>,
        report_f: bool,
        history: History,
    },
}

impl Segment {
    pub fn assign(self) -> Result<Assignment, ParseRefusal> {
        use OperatingClass::*;
        match self.class {
            Trackage => return Ok(Assignment::OutsideScope),
            Owned | Joint | Proprietary | Lease | ContingentRent => {}
            _ => {
                return Err(refusal(
                    None,
                    "720: a Schedule 700 subtotal is not a segment",
                ));
            }
        }
        if !self.maintained_by_respondent {
            return Ok(Assignment::OutsideScope);
        }
        let current = self.current;
        current.validate()?;
        let mut report_f = current.passenger_service;
        let (primary, history) = match self.use_kind {
            Use::PotentialAbandonment => {
                report_f = false;
                (
                    Some(Category::PotentialAbandonments),
                    History::NotApplicable,
                )
            }
            Use::PassengerOnly => {
                if !report_f || current.freight_million_gtm.num != 0 {
                    return Err(refusal(
                        None,
                        "720: dedicated passenger segment contradicts service",
                    ));
                }
                (Some(Category::F), History::NotApplicable)
            }
            Use::WayOrYardSwitching => (Some(Category::E), History::NotApplicable),
            Use::Freight => self.carried()?,
        };
        Ok(Assignment::Included {
            primary,
            report_f,
            history,
        })
    }

    fn carried(self) -> Result<(Option<Category>, History), ParseRefusal> {
        let Some(prior) = self.previous else {
            return Ok((None, History::UnsupportedField));
        };
        if prior.traffic.year.checked_add(1) != Some(self.current.year) || prior.years == 0 {
            return Ok((None, History::UnsupportedField));
        }
        if !prior.category.is_freight() {
            return Err(refusal(None, "720: incompatible prior category"));
        }
        let last = prior.traffic.density_band()?;
        let now = self.current.density_band()?;
        let mut qualifies = now == last;
        if cfg!(feature = "mut-r1-720-one-year") && now != prior.category && !qualifies {
            eprintln!("MUTANT_ACTIVATED: mut-r1-720-one-year (ignore prior qualifying density)");
            qualifies = true;
        }
        if now != prior.category && qualifies {
            Ok((
                Some(now),
                History::Reclassified {
                    as_of: self.current.year,
                },
            ))
        } else {
            let years = prior.years.checked_add(1).ok_or_else(overflow)?;
            Ok((Some(prior.category), History::Carried { years }))
        }
    }
}
