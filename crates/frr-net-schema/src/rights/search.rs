//! Bounded selection among explicitly supplied, complete operating legs.
//!
//! This selector checks alternatives in increasing physical span distance and
//! returns the first admitted service. Each candidate covers the whole requested
//! origin/destination pair with one operating carrier. It neither discovers
//! paths nor infers carrier handoffs. Admission remains the rights module's
//! responsibility, including its explicit scenario evidence and time scope.

use super::{
    AdmissionRequest, AdmittedOperation, EndpointPair, OperatingAction, OperatingLeg,
    OperatingLegId, RightsFinding,
};
use frr_core::{ContentHash, ids::ScenarioEpochId, key::RailroadId, time::TickInterval};
use std::fmt;

/// A complete service request, independent of any candidate's permission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceQuery {
    /// Restrict the actual operator, or allow any declared candidate operator.
    /// A haulage leg is evaluated using its actual host operator when `None`.
    pub operating_carrier: Option<RailroadId>,
    /// Exact commercial carrier requirement, including an explicitly absent one.
    pub commercial_carrier: Option<RailroadId>,
    /// Both the requested service endpoints and the required complete leg ends.
    pub endpoints: EndpointPair,
    pub action: OperatingAction,
    pub traffic: String,
    /// Nonempty half-open traversal window in `epoch`.
    pub window: TickInterval,
    pub epoch: ScenarioEpochId,
}

/// Limits rights admission attempts, including rejected candidates. Computing
/// distances and ranking the supplied finite set do not consume this budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchBudget {
    pub max_candidates: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateSummary {
    pub leg: OperatingLegId,
    /// Binds the full candidate, its ordered route and its permission.
    pub digest: ContentHash,
    /// Sum of actual directed span lengths, preserving repeated traversals.
    pub distance_mm: u128,
}

/// The complete enrolled candidate set and request for this one search. A
/// completed search makes no claim about other paths or the wider network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateScope {
    pub query: ServiceQuery,
    /// Ordered by actual distance, then stable leg identity; input order cannot
    /// affect selection, rejection order or budget consumption.
    pub candidates: Vec<CandidateSummary>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchReport {
    pub scope: CandidateScope,
    pub budget: SearchBudget,
    pub examined: usize,
    /// Every examined rejection, with its leg, right, predicate and evidence.
    /// Unresolved findings remain unresolved, even after the set is exhausted.
    pub findings: Vec<RightsFinding>,
}

impl SearchReport {
    /// Candidates not evaluated, in the order a larger budget would examine.
    pub fn remaining(&self) -> &[CandidateSummary] {
        &self.scope.candidates[self.examined..]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceSelection {
    pub leg: OperatingLegId,
    pub distance_mm: u128,
    pub admitted: AdmittedOperation,
    pub search: SearchReport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchInputError {
    DuplicateLeg(OperatingLegId),
    InvalidWindow,
    InvalidTraffic,
    DistanceOverflow(OperatingLegId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchFailure {
    InvalidInput(SearchInputError),
    /// Every supplied candidate was checked without an admitted result. The
    /// findings can still be unresolved; this is not proof of infeasibility.
    NoAdmittedCandidate(Box<SearchReport>),
    /// The budget ended before all supplied candidates could be checked.
    BudgetExhausted(Box<SearchReport>),
}

impl fmt::Display for SearchFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(reason) => write!(f, "invalid service candidate search: {reason:?}"),
            Self::NoAdmittedCandidate(report) => write!(
                f,
                "no admitted service among {} supplied candidates",
                report.scope.candidates.len(),
            ),
            Self::BudgetExhausted(report) => write!(
                f,
                "service search budget exhausted after {} of {} supplied candidates",
                report.examined,
                report.scope.candidates.len(),
            ),
        }
    }
}

impl std::error::Error for SearchFailure {}

/// Select the shortest admitted complete leg in the supplied finite set.
///
/// Candidate identities must be unique. Ranking uses the sum of each route's
/// versioned span lengths in integer millimetres, then its stable leg ID. Thus
/// an overhead-only short option cannot hide a longer local-service option, and
/// equal-distance alternatives have the same order across caller permutations.
///
/// The requested endpoints are independently passed as both operating-leg and
/// shipment endpoints. A candidate covering only a sub-leg is not a complete
/// service, and a permission's endpoint values never replace the query. With no
/// operator filter, each candidate is checked using its own actual operator;
/// commercial responsibility never substitutes for physical operation.
pub fn select_service(
    candidates: &[OperatingLeg],
    query: &ServiceQuery,
    budget: SearchBudget,
) -> Result<ServiceSelection, SearchFailure> {
    if super::validate_window(query.window).is_err() {
        return Err(SearchFailure::InvalidInput(SearchInputError::InvalidWindow));
    }
    if super::validate_traffic(&query.traffic).is_err() {
        return Err(SearchFailure::InvalidInput(
            SearchInputError::InvalidTraffic,
        ));
    }

    // Check identities before admission, including when the budget is zero.
    // Sorting first gives a deterministic error if several IDs are duplicated.
    let mut ordered: Vec<_> = candidates.iter().collect();
    ordered.sort_unstable_by_key(|leg| leg.spec().id);
    if let Some(pair) = ordered
        .windows(2)
        .find(|pair| pair[0].spec().id == pair[1].spec().id)
    {
        return Err(SearchFailure::InvalidInput(SearchInputError::DuplicateLeg(
            pair[0].spec().id,
        )));
    }

    let mut ranked = Vec::with_capacity(ordered.len());
    for leg in ordered {
        let distance_mm = leg
            .spec()
            .route
            .iter()
            .try_fold(0_u128, |total, span| {
                total.checked_add(u128::from(span.span.length().get()))
            })
            .ok_or(SearchFailure::InvalidInput(
                SearchInputError::DistanceOverflow(leg.spec().id),
            ))?;
        ranked.push((distance_mm, leg));
    }
    ranked.sort_unstable_by_key(|(distance, leg)| (*distance, leg.spec().id));
    let mut report = SearchReport {
        scope: CandidateScope {
            query: query.clone(),
            candidates: ranked
                .iter()
                .map(|(distance_mm, leg)| CandidateSummary {
                    leg: leg.spec().id,
                    digest: leg.digest(),
                    distance_mm: *distance_mm,
                })
                .collect(),
        },
        budget,
        examined: 0,
        findings: Vec::new(),
    };

    for (distance_mm, leg) in ranked.iter().take(budget.max_candidates) {
        let spec = leg.spec();
        let admitted = leg.admit(AdmissionRequest {
            position: 0,
            route: &spec.route,
            operating_carrier: query.operating_carrier.unwrap_or(spec.operating_carrier),
            commercial_carrier: query.commercial_carrier,
            action: query.action,
            traffic: &query.traffic,
            window: query.window,
            epoch: query.epoch,
            leg_endpoints: Some(query.endpoints),
            shipment_endpoints: Some(query.endpoints),
        });
        report.examined += 1;
        match admitted {
            Ok(admitted) => {
                return Ok(ServiceSelection {
                    leg: spec.id,
                    distance_mm: *distance_mm,
                    admitted,
                    search: report,
                });
            }
            Err(finding) => report.findings.push(finding),
        }
    }

    if report.examined < report.scope.candidates.len() {
        Err(SearchFailure::BudgetExhausted(Box::new(report)))
    } else {
        Err(SearchFailure::NoAdmittedCandidate(Box::new(report)))
    }
}
