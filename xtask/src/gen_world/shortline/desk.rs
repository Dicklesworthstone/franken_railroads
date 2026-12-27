//! The same plan and yard branch must supply all desks. No qualification
//! branch, unplaced order or projected revenue can enter management close.
use super::{
    commerce, duty, itinerary, local, maintenance, qualification, routes, supply, treasury,
};
use frr_core::Digest;
use frr_crew::hos::synthetic::DutyProposal;
use frr_gen::{
    generated::{
        GeneratedTables,
        shortline::{
            ShortlineSetup,
            local::{Classified, DeliveryRun, ExchangeReceipt},
        },
    },
    world::AnswerKey,
};
use frr_ledger::Statement;

pub(super) struct Manifest {
    pub bookings: Vec<commerce::Booking>,
    pub supply: supply::Supply,
    pub trips: itinerary::Trips,
    pub crew: duty::Roster,
    pub job: DutyProposal,
    pub dispatch: qualification::Dispatch,
    pub routes: Vec<routes::Receipt>,
    resources: Digest,
}

pub(super) struct Service<'a> {
    pub yard: Classified<'a>,
    pub deliveries: DeliveryRun,
    pub exchange: ExchangeReceipt,
    pub labour: local::Labour,
    pub maintained: Vec<frr_core::key::UnitId>,
}

impl Manifest {
    pub(super) fn plan(
        t: &GeneratedTables,
        s: &ShortlineSetup,
        resources: Digest,
    ) -> Result<Self, String> {
        let bookings = commerce::Book::load(s)?.intake(t, s)?;
        let supply = supply::allocate(t, s, &bookings)?;
        let trips = itinerary::plan(t, s, &bookings, &supply, resources, s.lead.start.t)?;
        if !trips.missed.is_empty() || trips.plans.len() != bookings.len() {
            return Err("missed Shortline boarding requires replanning".into());
        }
        let crew = duty::roster(t, s, resources)?;
        let job = duty::proposal(t, s)?;
        let deadlines = crew
            .project(&job)
            .map_err(|e| format!("Shortline duty: {e:?}"))?;
        if deadlines.operating.is_none() || deadlines.tour_duty_ms == 0 {
            return Err("Shortline crew has no operating work".into());
        }
        let dispatch = qualification::assign(t, s, &crew, &job)?;
        let routes = routes::plan(t, s, &supply, &dispatch)?;
        Ok(Self {
            routes,
            dispatch,
            bookings,
            supply,
            trips,
            crew,
            job,
            resources,
        })
    }

    pub(super) fn operate<'a>(
        &self,
        s: &'a ShortlineSetup,
        answer: &AnswerKey<'_>,
        mut yard: Classified<'a>,
    ) -> Result<Service<'a>, String> {
        if self.resources != answer.operating.resources {
            return Err("operating setup changed after planning".into());
        }
        let t = answer.generated.ok_or("missing local services")?;
        let maintained = maintenance::execute(s, t, &yard, self, self.resources)?;
        let deliveries = yard
            .deliver()
            .map_err(|e| format!("Shortline delivery: {e:?}"))?;
        let last = deliveries.trips.last().ok_or("no commercial placements")?;
        let order = yard
            .exchange_order(last, t)
            .map_err(|e| format!("Shortline partner order: {e:?}"))?;
        let exchange = yard
            .exchange(answer, last, order)
            .map_err(|e| format!("Shortline partner receipt: {e:?}"))?;
        routes::replay(t, s, self, &yard, &deliveries, &exchange)?;
        let labour = local::tour(&self.crew, s, &self.job, &deliveries, &exchange)?;
        if self.dispatch.power.train != s.lead.train
            || self.dispatch.employee != self.crew.local.employee
            || labour.pricing.charges.iter().any(|c| {
                c.duty.employee != self.dispatch.employee
                    || c.duty.train != self.dispatch.power.train
                    || c.earned_at != self.dispatch.through
            })
        {
            return Err("crew or locomotive release differs from assignment".into());
        }
        Ok(Service {
            maintained,
            yard,
            deliveries,
            exchange,
            labour,
        })
    }

    pub(super) fn close(
        &self,
        s: &ShortlineSetup,
        answer: &AnswerKey<'_>,
        service: &Service<'_>,
    ) -> Result<(usize, Statement), String> {
        if self.resources != answer.operating.resources {
            return Err("operating setup changed before settlement".into());
        }
        let bills = treasury::invoice(
            s,
            self.resources,
            &self.bookings,
            &self.supply,
            &self.trips,
            &service.yard,
            &service.deliveries,
        )?;
        let count = bills.len();
        let statement = treasury::close(
            s,
            answer,
            &service.yard,
            &service.exchange,
            &service.labour,
            bills,
        )?;
        Ok((count, statement))
    }
}
