//! One scripted partner under an explicit synthetic agreement. The network
//! junction stays a candidate. Only the dated scenario leg authorizes travel.
use super::*;
use crate::{
    generated::{identities, permissions},
    world::AnswerKey,
};
use frr_core::{key::RailroadId, quantity::DurationMs};
use frr_net_schema::rights::{AdmissionRequest, OperatingAction};
use frr_yard::{
    CustodyOn, CutAccess, CutId, EventKey, HandoffAttemptId, HandoffLineageId, YardEvent,
    YardEventKind, YardObs,
};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExchangeTerms {
    pub receiver: RailroadId,
    pub attempt: HandoffAttemptId,
    pub lineage: HandoffLineageId,
    release_after_return_ms: u64,
    ack_ms: u64,
    transfer_ms: u64,
    confirm_ms: u64,
    cutoff_ms: u64,
    pub receipt_cents: u64,
}

impl ExchangeTerms {
    pub fn planned_confirmation(self, arrival: Tick) -> Result<Tick, LocalError> {
        after(
            after(after(arrival, self.ack_ms)?, self.transfer_ms)?,
            self.confirm_ms,
        )
    }

    pub(in crate::generated::shortline) fn validate(self) -> Result<(), WorldError> {
        if self.receiver.get() < 2
            || self.attempt.get() == 0
            || self.lineage.get() == 0
            || [
                self.release_after_return_ms,
                self.ack_ms,
                self.transfer_ms,
                self.confirm_ms,
                self.cutoff_ms,
                self.receipt_cents,
            ]
            .contains(&0)
            || self
                .ack_ms
                .checked_add(self.transfer_ms)
                .and_then(|v| v.checked_add(self.confirm_ms))
                .is_none_or(|v| v > self.cutoff_ms)
        {
            return Err(invalid("bad Shortline partner agreement"));
        }
        Ok(())
    }
}

/// Actual release and partner response may be late. Admission checks the
/// whole sequence against the minimum work times and the agreed cutoff.
#[derive(Clone, Copy, Debug)]
pub struct ExchangeOrder {
    pub receiver: RailroadId,
    pub release: Tick,
    pub acknowledged: Tick,
    pub delivered: Tick,
    pub confirmed: Tick,
}

#[derive(Debug)]
#[non_exhaustive]
pub struct ExchangeReceipt {
    pub pickup: CompletedWork,
    pub car: EntityKey,
    pub from: RailroadId,
    pub to: RailroadId,
    pub attempt: HandoffAttemptId,
    pub lineage: HandoffLineageId,
    pub offered: EventKey,
    pub acknowledged: EventKey,
    pub delivered: EventKey,
    pub confirmed: EventKey,
    pub cutoff: Tick,
}

fn after(start: Tick, ms: u64) -> Result<Tick, LocalError> {
    start
        .checked_add(DurationMs::new(ms))
        .map_err(|_| Invalid("exchange time overflow"))
}

impl Classified<'_> {
    pub fn exchange_order(
        &self,
        delivery: &CompletedWork,
        t: &GeneratedTables,
    ) -> Result<ExchangeOrder, LocalError> {
        self.placement(delivery)?;
        let terms = self.setup.exchange;
        let arrival = t
            .services
            .last()
            .ok_or(Invalid("no interchange stop"))?
            .value
            .window
            .end;
        let acknowledged = after(arrival, terms.ack_ms)?;
        let delivered = after(acknowledged, terms.transfer_ms)?;
        Ok(ExchangeOrder {
            receiver: terms.receiver,
            release: after(delivery.returned.t, terms.release_after_return_ms)?,
            acknowledged,
            delivered,
            confirmed: terms.planned_confirmation(arrival)?,
        })
    }

    /// A refused handoff leaves both the release and the pickup unapplied.
    pub fn exchange(
        &mut self,
        answer: &AnswerKey<'_>,
        delivery: &CompletedWork,
        order: ExchangeOrder,
    ) -> Result<ExchangeReceipt, LocalError> {
        let (_, call) = self.placement(delivery)?;
        let t = answer.generated.ok_or(Invalid("missing partner service"))?;
        let setup = t
            .shortline_setup(answer.operating)
            .map_err(|_| Invalid("foreign operating setup"))?;
        let terms = self.setup.exchange;
        let [.., prior, arrival] = t.services.as_slice() else {
            return Err(Invalid("missing final pair of services"));
        };
        let leg = t.legs.last().ok_or(Invalid("missing partner leg"))?;
        let spec = leg.spec();
        let from = spec.operating_carrier;
        let to = order.receiver;
        let route = &arrival.value;
        let window = route.window;
        let cutoff = after(window.end, terms.cutoff_ms)?;
        let ids = identities("gen:shortline/v1").map_err(|_| Invalid("unknown family"))?;
        let junction =
            permissions::handoff(&t.network, &ids).map_err(|_| Invalid("no junction"))?;
        if setup.lead.train != self.setup.lead.train
            || setup.card != self.setup.card
            || answer.rights.interchanges.as_slice() != std::slice::from_ref(&junction)
            || route.train != self.setup.lead.train
            || prior.value.train != route.train
            || route.operating_leg != leg.digest()
            || window != spec.window
            || route.origin != prior.value.destination
            || prior.value.window.end != delivery.departed.t
            || !self
                .setup
                .local
                .spurs
                .iter()
                .any(|s| s.car == call.car && s.site == route.origin)
            || !t.sites.iter().any(|s| {
                s.key == route.destination
                    && s.value.role == "interchange"
                    && s.value.anchor == t.network.interchange.to_bytes()
            })
            || spec.action != OperatingAction::Interchange
            || spec
                .leg_endpoints
                .is_none_or(|pair| pair.destination != junction.facility)
            || from != ids.railroad
            || to != terms.receiver
        {
            return Err(Invalid("wrong junction, parties or final service"));
        }
        if order.release < after(delivery.returned.t, terms.release_after_return_ms)?
            || order.acknowledged < after(window.end, terms.ack_ms)?
            || order.delivered < after(order.acknowledged, terms.transfer_ms)?
            || order.confirmed < after(order.delivered, terms.confirm_ms)?
            || order.confirmed > cutoff
        {
            return Err(Invalid("outside the scripted interchange window"));
        }
        for (i, carrier) in [from, to].into_iter().enumerate() {
            let binding = answer
                .carriers
                .resolve(carrier, window.start)
                .ok_or(Invalid("missing dated interchange party"))?;
            if binding.firm != ids.firms[i]
                || binding.party != ids.parties[i]
                || !binding.valid.contains(order.confirmed)
            {
                return Err(Invalid("unbound interchange party"));
            }
        }
        leg.admit(AdmissionRequest {
            position: 0,
            route: &spec.route,
            operating_carrier: from,
            commercial_carrier: None,
            action: OperatingAction::Interchange,
            traffic: &spec.traffic,
            window,
            epoch: self.setup.epoch.id(),
            leg_endpoints: spec.leg_endpoints,
            shipment_endpoints: None,
        })
        .map_err(|_| Invalid("no interchange operating permission"))?;
        let mut next = self.clone();
        let pickup = next.released_pickup(delivery, order.release)?;
        let car = call.car;
        if !next.recorded(&pickup, YardEventKind::Pull)
            || pickup.returned.t > window.start
            || pickup.actions.len() != 1
            || pickup.actions[0].1.car != car
            || pickup.actions[0].1.track != call.track
        {
            return Err(Invalid("missed interchange connection or wrong car"));
        }
        let home = self
            .setup
            .blocks
            .iter()
            .find(|b| b.cars.contains(&car))
            .ok_or(Invalid("unassigned partner car"))?
            .classify
            .track;
        let [track] = self.setup.yard().spec.interchange.as_slice() else {
            return Err(Invalid("missing partner track"));
        };
        let destination = track.id;
        if next.cars(home)? != [car] || !next.cars(destination)?.is_empty() {
            return Err(Invalid("interchange occupation differs from agreement"));
        }
        let cut = CutId(self.setup.local.outbound);
        let source = CutAccess {
            track: home,
            end: TrackEnd::A,
            cut,
            expected_order: next.state.name_cut(cut, vec![car])?,
        };
        let attempt = terms.attempt;
        let lineage = terms.lineage;
        let offer = next.state.prepare_handoff(
            attempt,
            source,
            (from, to),
            (destination, TrackEnd::A, self.setup.lead.lead),
            cutoff,
            [(car, lineage, CustodyOn::ConfirmedReceipt, vec![])],
        )?;
        let target = self.setup.lead.start.target;
        next.apply(window.end, target, &offer)?;
        let offered = next.at;
        next.apply(
            order.acknowledged,
            target,
            &YardEvent::InterchangeAcknowledged {
                attempt,
                reservation: None,
                cutoff,
            },
        )?;
        let acknowledged = next.at;
        next.apply(
            order.delivered,
            target,
            &YardEvent::InterchangeDelivered { cut, to, attempt },
        )?;
        let delivered = next.at;
        if next.cars(destination)? != [car]
            || !next.cars(home)?.is_empty()
            || next.state.custody_due(car, lineage).is_some()
        {
            return Err(Invalid("physical delivery or custody disagreement"));
        }
        let receipt = next.apply(
            order.confirmed,
            target,
            &YardEvent::InterchangeReceived { cut, from, attempt },
        )?;
        let confirmed = next.at;
        let due = YardObs::CustodyDue {
            attempt,
            car,
            lineage,
            from,
            to,
            on: CustodyOn::ConfirmedReceipt,
            at: confirmed,
        };
        if next.state.custody_due(car, lineage) != Some((attempt, confirmed))
            || !receipt.obs.contains(&due)
        {
            return Err(Invalid("missing confirmed custody obligation"));
        }
        *self = next;
        Ok(ExchangeReceipt {
            pickup,
            car,
            from,
            to,
            attempt,
            lineage,
            offered,
            acknowledged,
            delivered,
            confirmed,
            cutoff,
        })
    }
}
