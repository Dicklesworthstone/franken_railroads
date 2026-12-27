//! The Shortline calendar is a synthetic projection. It neither consults the
//! host's time zone nor claims to predict a jurisdiction's future decisions.
use super::{Digest, WorldError, invalid};
use frr_core::time::{
    CivilDate, LocalResolution, LocalTime, OperatingCalendar, PinnedZoneRules, ScenarioEpoch,
    UtcMillis, ZoneRules, ZoneRulesId, ZoneTransition,
};
use serde::Serialize;

const HOUR: i64 = 3_600_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct YardCalendar {
    pub operating: OperatingCalendar,
    pub rules: PinnedZoneRules,
}

impl YardCalendar {
    pub(super) fn chicago(zone: &ZoneRulesId) -> Result<Self, WorldError> {
        if zone.as_str() != "America/Chicago" {
            return Err(invalid("unregistered Shortline serving zone"));
        }
        // Cover the full range of the generator's epoch draws, a preceding
        // history year, and at least three service years after the last draw.
        let mut changes = Vec::new();
        for year in 2105..2121 {
            for (month, earliest, hour, offset) in [(3, 8, 8, -5), (11, 1, 7, -6)] {
                let date = CivilDate::new(year, month, earliest)
                    .map_err(|_| invalid("invalid synthetic transition date"))?;
                // Unix day zero was a Thursday.
                let sunday = date
                    .checked_add_days((3 - date.days_since_unix_epoch()).rem_euclid(7))
                    .map_err(|_| invalid("transition outside calendar"))?;
                changes.push(ZoneTransition {
                    at: UtcMillis::new(
                        sunday.days_since_unix_epoch() * super::super::DAY + hour * HOUR,
                    ),
                    seconds_east: offset * 3600,
                });
            }
        }
        let january = |year| {
            CivilDate::new(year, 1, 1)
                .and_then(CivilDate::start_of_day)
                .map_err(|_| invalid("invalid calendar boundary"))
        };
        let chicago = ZoneRules::new(
            zone.clone(),
            january(2105)?,
            january(2121)?,
            -6 * 3600,
            changes,
        )
        .map_err(|_| invalid("invalid Shortline zone rules"))?;
        let rules =
            PinnedZoneRules::new(Digest::hash(b"frr.gen.synthetic-chicago/v1"), vec![chicago])
                .map_err(|_| invalid("invalid Shortline zone revision"))?;
        let midnight =
            LocalTime::new(0, 0, 0, 0).map_err(|_| invalid("invalid operating boundary"))?;
        let operating = OperatingCalendar::new(
            zone.clone(),
            rules.revision(),
            midnight,
            LocalResolution::RequireOffset,
        );
        Ok(Self { operating, rules })
    }

    pub(in crate::generated) fn epoch(&self, day: CivilDate) -> Result<ScenarioEpoch, WorldError> {
        let (origin, _) = self
            .rules
            .operating_interval(day, &self.operating)
            .map_err(|_| invalid("Shortline origin outside calendar"))?;
        Ok(ScenarioEpoch::new(origin, self.operating.digest()))
    }
}
