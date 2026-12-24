//! MF-2 actor eligibility (BD-0020; plan §6.3, §11.3, §27): one delivery cursor per principal, or a
//! dated per-principal visibility, decides what an `InformationCut::Actor` may read. A single
//! availability time per datum cannot represent a bilateral report delivered at two positions,
//! same-tick ordered deliveries, a correction dated visible to two desks at different times, or a
//! withdrawn grant (`docs/adr/ADR-TBA-per-principal-availability.md`).
//!
//! Rules (DESIGN):
//! - `Cursor` basis: the cut's delivery cursor must be for the cut's principal, witnessed by the
//!   relation (same principal and generation, at or before the witnessed revision) and, for a
//!   simulated replay, for the replay's generation. A datum is admitted iff it was delivered to that
//!   principal in that generation at a revision at or before the cursor's; equal ticks are ordered
//!   by revision, never by arrival or wall clock.
//! - `Dated` basis: a non-simulation cut with no cursor; a datum is admitted iff its dated
//!   visibility to that principal resolves by the cutoff.
//! - No basis, or a mismatched one, establishes no eligibility (RC-250 before any read).
//!
//! `ReplayTarget`, `VisibilityBasisView`, `ActorEligible` and `DatumVisibility` are this bead's names
//! (HYPOTHESIS; the plan fixes their content). The `Cursor` view carries the witnessed delivery's
//! tick and the `Dated` view carries instants already resolved to UTC by Waybill's projection
//! (HYPOTHESIS shapes).

use std::collections::BTreeMap;

use frr_core::digest::ContentHash;
use frr_core::ids::{PrincipalRef, WorldGeneration, WorldId};
use frr_core::time::{DeliveryCursor, Tick, UtcMillis};

use super::{InformationCut, refuse_cut_ineligible};
use crate::claim::ClaimRefusal;

/// The replay an actor cut is requested for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplayTarget {
    pub world: Option<WorldId>,
    pub generation: Option<WorldGeneration>,
    pub simulation: bool,
}

/// The principal's basis of visibility, as projected from Waybill's frozen `VisibilityRelation`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisibilityBasisView {
    /// The delivery position the relation witnesses for the principal, and the tick it was reached.
    Cursor {
        witnessed: DeliveryCursor,
        tick: Tick,
    },
    /// Dated visibility of each admitted datum to the principal.
    Dated(Vec<(ContentHash, UtcMillis)>),
}

/// One admitted datum or immutable report version, with its per-principal visibility.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatumVisibility {
    pub datum: ContentHash,
    /// Publication time: a clock, never a delivery.
    pub published: Tick,
    /// Each delivery to a principal: its position and the tick it happened.
    pub deliveries: Vec<(DeliveryCursor, Tick)>,
    /// Dated visibility to each principal.
    pub dated: Vec<(PrincipalRef, UtcMillis)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Rule {
    Cursor {
        cursor: DeliveryCursor,
        tick: Tick,
    },
    Dated {
        cutoff: UtcMillis,
        visible: BTreeMap<ContentHash, UtcMillis>,
    },
}

/// Proven actor eligibility: what this principal's cut may admit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActorEligible {
    principal: PrincipalRef,
    rule: Rule,
}

/// The MF-2 predicate. `resolve` calls it for every `Actor` cut before any input or cache read.
pub fn actor_eligibility(
    cut: &InformationCut,
    target: &ReplayTarget,
    basis: Option<&VisibilityBasisView>,
    cutoff: UtcMillis,
) -> Result<ActorEligible, ClaimRefusal> {
    let InformationCut::Actor {
        principal,
        delivery,
        ..
    } = cut
    else {
        return Err(refuse_cut_ineligible(
            "actor eligibility asked of a non-Actor cut",
        ));
    };
    match basis {
        None => Err(refuse_cut_ineligible(
            "no visibility basis: actor eligibility is unproved",
        )),
        Some(VisibilityBasisView::Cursor { witnessed, tick }) => {
            let Some(c) = delivery else {
                return Err(refuse_cut_ineligible(
                    "Cursor visibility requires a delivery cursor",
                ));
            };
            if c.principal != *principal {
                return Err(refuse_cut_ineligible(
                    "delivery cursor belongs to another principal",
                ));
            }
            if target.simulation && (c.generation.is_none() || c.generation != target.generation) {
                return Err(refuse_cut_ineligible(
                    "delivery cursor is for another world generation",
                ));
            }
            if witnessed.principal != *principal
                || witnessed.generation != c.generation
                || c.revision > witnessed.revision
            {
                return Err(refuse_cut_ineligible(
                    "the visibility relation does not witness this delivery cursor",
                ));
            }
            Ok(ActorEligible {
                principal: *principal,
                rule: Rule::Cursor {
                    cursor: *c,
                    tick: *tick,
                },
            })
        }
        Some(VisibilityBasisView::Dated(visible)) => {
            if delivery.is_some() {
                return Err(refuse_cut_ineligible(
                    "Dated visibility takes no delivery cursor",
                ));
            }
            if target.simulation {
                return Err(refuse_cut_ineligible(
                    "Dated visibility is non-simulation only",
                ));
            }
            let dates: BTreeMap<_, _> = visible.iter().copied().collect();
            if dates.len() != visible.len() {
                return Err(refuse_cut_ineligible("ambiguous dated visibility"));
            }
            Ok(ActorEligible {
                principal: *principal,
                rule: Rule::Dated {
                    cutoff,
                    visible: dates,
                },
            })
        }
    }
}

impl ActorEligible {
    pub const fn principal(&self) -> PrincipalRef {
        self.principal
    }

    /// Whether this actor's cut admits `d`.
    pub fn admits(&self, d: &DatumVisibility) -> bool {
        if cfg!(feature = "mut-mf2-single-availability-time") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-mf2-single-availability-time (one availability time per datum)"
            );
            return match &self.rule {
                Rule::Cursor { tick, .. } => d
                    .deliveries
                    .iter()
                    .map(|(_, t)| *t)
                    .min()
                    .is_some_and(|t| t <= *tick),
                Rule::Dated { cutoff, .. } => d
                    .dated
                    .iter()
                    .map(|(_, t)| *t)
                    .min()
                    .is_some_and(|t| t <= *cutoff),
            };
        }
        match &self.rule {
            Rule::Cursor { cursor, tick } => {
                if cfg!(feature = "mut-epi-admit-at-publication") {
                    eprintln!("MUTANT_ACTIVATED: mut-epi-admit-at-publication (ignoring delivery)");
                    return d.published <= *tick;
                }
                if cfg!(feature = "mut-mf2-admit-at-publication") {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-mf2-admit-at-publication (availability at publication, not delivery)"
                    );
                    return d.published <= *tick;
                }
                d.deliveries.iter().any(|(to, at)| {
                    to.principal == cursor.principal
                        && to.generation == cursor.generation
                        && *at <= *tick
                        && if cfg!(feature = "mut-epi-equal-ts-beyond-cursor") {
                            eprintln!("MUTANT_ACTIVATED: mut-epi-equal-ts-beyond-cursor (tick without revision)");
                            true
                        } else if cfg!(feature = "mut-mf2-equal-ts-beyond-cursor") {
                            eprintln!("MUTANT_ACTIVATED: mut-mf2-equal-ts-beyond-cursor (rows at the cursor tick admitted)");
                            *at <= *tick
                        } else {
                            to.revision <= cursor.revision
                        }
                })
            }
            Rule::Dated { cutoff, visible } => {
                let mut dates = d
                    .dated
                    .iter()
                    .filter(|(p, _)| *p == self.principal)
                    .map(|(_, t)| *t);
                let row = dates.next();
                let pinned = visible.get(&d.datum).copied();
                dates.next().is_none()
                    && !matches!((row, pinned), (Some(a), Some(b)) if a != b)
                    && pinned.or(row).is_some_and(|t| t <= *cutoff)
            }
        }
    }
}
