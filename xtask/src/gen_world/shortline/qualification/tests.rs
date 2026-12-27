use super::super::{duty, tests::inspect_tour};
use super::*;

#[test]
fn assignments_bind_operator_credential_territory_and_actual_power() {
    inspect_tour(42, |t, s, answer| {
        let crew = duty::roster(t, s, answer.operating.resources).unwrap();
        let job = duty::proposal(t, s).unwrap();
        let make = || call(t, s, &crew, &job).unwrap();
        let good = assign(t, s, &crew, &job).unwrap();
        assert_eq!(good.employee, t.schedules[0].value.crew);
        assert_eq!(good.through, job.suffix.last().unwrap().to);
        assert_eq!(good.power.units[0].locomotive, s.local.road_engine);
        let mut absent = make();
        absent.qualifications.certs.clear();
        assert!(absent.check().unwrap_err().contains("Unqualified"));
        let mut expired = make();
        expired.qualifications.certs[0].1.valid.1 = expired.request.on_duty_at;
        assert!(expired.check().unwrap_err().contains("Expired"));
        let mut border = make();
        border.qualifications.territory[0].2 = good.through;
        assert_eq!(border.check().unwrap(), good.employee);
        border.qualifications.territory[0].2 = Tick::new(good.through.get() - 1);
        assert!(border.check().unwrap_err().contains("Territory"));
        let mut late = make();
        late.delivered.calls[0].delivered_at = Tick::new(late.delivered.as_of.get() + 1);
        assert!(late.check().unwrap_err().contains("Unavailable"));
        let mut gap = make();
        gap.delivered.reported[0].to = Tick::new(gap.delivered.as_of.get() - 1);
        assert!(gap.check().unwrap_err().contains("Unavailable"));
        let (mut unit, duty) = power(t, s, &job).unwrap();
        assert_eq!(unit.mass.get(), 180_000);
        assert_eq!(unit.length.get(), s.local.engine_mm);
        unit.serviceable = false;
        assert!(allocate(s, unit, duty).unwrap_err().contains("shortfall"));
        unit.serviceable = true;
        unit.available_at = Tick::new(duty.occupied.start.get() + 1);
        assert!(allocate(s, unit, duty).unwrap_err().contains("shortfall"));
        unit.available_at = duty.occupied.start;
        assert_eq!(allocate(s, unit, duty).unwrap(), good.power);
        let mut missing = crew;
        missing.openings.clear();
        assert!(assign(t, s, &missing, &job).is_err());
        eprintln!(
            "D5 admitted only the named engine and engineer, rejecting late power, lapsed territory, absent credential, and broken rest or delivery cuts."
        );
    });
}
