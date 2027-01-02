//! Independent physical search only runs when the operating search did
//! not already establish a path. It cannot affect service authorization.
use super::*;
use frr_core::quantity::Mm;
use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Connectivity {
    Path(Vec<DirectedSpan>),
    /// No path through the enrolled, fully examined track and turns.
    Unavailable,
    Unresolved,
    BudgetLimited,
}

struct Arrival {
    at: Stop,
    via: Option<(usize, DirectedSpan)>,
}

impl RightsView<'_> {
    /// A request may start or finish inside a link. Intermediate turns
    /// are possible only at an anchor, with support in the dated view.
    fn departures(&self, at: Stop, to: Stop, link: LinkId) -> Vec<DirectedSpan> {
        let t = &self.tracks[&link];
        let Some(&(base, _)) = t.spans.first() else {
            return vec![];
        };
        let mut out = vec![];
        let id = base.link();
        let slots: BTreeSet<_> = t.spans.iter().map(|(s, _)| s.track()).collect();
        for slot in slots {
            for direction in [TravelDirection::Increasing, TravelDirection::Decreasing] {
                let increasing = direction == TravelDirection::Increasing;
                let a = match at {
                    Stop::Junction(node) if increasing && node == t.first => 0,
                    Stop::Junction(node) if !increasing && node == t.last => t.length,
                    Stop::Interior(l, m, k) if l == id && slot == k => m.offset().get(),
                    _ => continue,
                };
                let b = match to {
                    Stop::Interior(l, m, k)
                        if id == l
                            && slot == k
                            && (if increasing {
                                m.offset().get() > a
                            } else {
                                m.offset().get() < a
                            }) =>
                    {
                        m.offset().get()
                    }
                    _ if increasing => t.length,
                    _ => 0,
                };
                let start = Mm::new(a.min(b));
                let end = Mm::new(a.max(b));
                let span = if let Some(period) = base.start().period() {
                    let end = if start != Mm::ZERO && end == period {
                        Mm::ZERO
                    } else {
                        end
                    };
                    SpanRef::circular(id, start, end, period, slot)
                } else {
                    SpanRef::linear(id, start, end, slot)
                };
                if let Ok(span) = span {
                    out.push(DirectedSpan { span, direction })
                }
            }
        }
        out
    }

    pub(super) fn connectivity(&self, request: &Request, result: &mut Answer) -> Connectivity {
        if !result.legs.is_empty() {
            return Connectivity::Path(
                result
                    .legs
                    .iter()
                    .flat_map(|l| l.route.iter().copied())
                    .collect(),
            );
        }
        let (Some(at), Some(to)) = (
            self.site(request.endpoints.origin),
            self.site(request.endpoints.destination),
        ) else {
            return Connectivity::Unresolved;
        };
        let mut arrivals = vec![Arrival { at, via: None }];
        let mut frontier = VecDeque::from([0]);
        let mut seen = BTreeSet::new();
        let mut gap = false;
        while let Some(i) = frontier.pop_front() {
            let at = arrivals[i].at;
            let previous = arrivals[i].via.map(|(_, s)| s);
            let links: &[LinkId] = match &at {
                Stop::Interior(l, _, _) => std::slice::from_ref(&l.link),
                Stop::Junction(a) => self.incident.get(a).map_or(&[], Vec::as_slice),
            };
            for &link in links {
                for step in self.departures(at, to, link) {
                    if previous.is_some_and(|p| {
                        p.span.link() == step.span.link() && p.direction != step.direction
                    }) {
                        continue;
                    }
                    if result.physical_examined >= request.budget.saturating_sub(result.examined) {
                        return Connectivity::BudgetLimited;
                    }
                    result.physical_examined += 1;
                    if let Some(p) = previous
                        && let Err((_, why)) = self.turn(p, step)
                    {
                        gap |= why != Permission::OutsideScope;
                        continue;
                    }
                    if let Err(why) = self.tracks[&link].supports(step.span) {
                        gap |= why != Permission::OutsideScope;
                        continue;
                    }
                    let Some(end) = self.station(step, false) else {
                        gap = true;
                        continue;
                    };
                    if end == to {
                        let mut path = vec![step];
                        let mut cursor = i;
                        while let Some((parent, via)) = arrivals[cursor].via {
                            path.push(via);
                            cursor = parent;
                        }
                        path.reverse();
                        return Connectivity::Path(path);
                    }
                    // The last approach controls the legal physical turns.
                    // Visiting just the anchor can suppress a valid detour.
                    if seen.insert((end, link, step.span.track(), step.direction)) {
                        frontier.push_back(arrivals.len());
                        arrivals.push(Arrival {
                            at: end,
                            via: Some((i, step)),
                        });
                    }
                }
            }
        }
        if gap {
            Connectivity::Unresolved
        } else {
            Connectivity::Unavailable
        }
    }
}
