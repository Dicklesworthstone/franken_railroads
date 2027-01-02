//! Resolve a connected component before consuming any support. Both
//! releases have separate LinkId namespaces, even when a key survives.
use super::geometry::{self, Edge, Fit};
use super::{
    Assignment, AttestationRef, ChainageInterval, Fault, LicenceLane, LineageEvent,
    LineageEvidence, LineageReport, LinkId, Orientation, Survey,
};
use frr_net_schema::{LineageKind, NativeKey, NetClass, SourceKey};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alternative {
    pub old: LinkId,
    pub new: LinkId,
    pub source: Vec<ChainageInterval>,
    pub target: Vec<ChainageInterval>,
    pub direction: Option<Orientation>,
    pub old_milli: u16,
    pub new_milli: u16,
    /// None when no full or partition bound <=20 m was certified.
    pub distance_mm: Option<u32>,
    pub same_key: bool,
    pub same_nodes: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pair: [super::ReleaseSetId; 2],
    pub old: Vec<LinkId>,
    pub new: Vec<LinkId>,
    pub alternatives: Vec<Alternative>,
}

/// A selection resolves one complete queued component. The viewer
/// supplies only choices between already checked assignments. It cannot
/// introduce coordinates, hide an unassigned old link or reuse a target.
pub struct Selection {
    review: Review,
    pairs: BTreeMap<LinkId, LinkId>,
    who: AttestationRef,
}

impl Selection {
    /// The trusted viewer supplies the complete visible-layer set,
    /// including any unused capabilities. Bind the choice to what was
    /// actually offered and check the survey pair again at application.
    pub fn from_viewer(
        review: &Review,
        principal: &frr_src::taint::Principal,
        who: AttestationRef,
        pairs: BTreeMap<LinkId, LinkId>,
    ) -> Result<Self, Fault> {
        use frr_src::taint::{Principal, Store};
        let Principal::HumanAttestation { visible_layers } = principal else {
            return Err(Fault::Attestation);
        };
        if visible_layers.len() != 1
            || !visible_layers.contains(&Store::Open)
            || pairs.is_empty()
            || !pairs.keys().copied().eq(review.old.iter().copied())
            || pairs.values().collect::<BTreeSet<_>>().len() != pairs.len()
            || pairs.iter().any(|(a, b)| {
                !review
                    .alternatives
                    .iter()
                    .any(|x| (x.old, x.new) == (*a, *b))
            })
        {
            return Err(Fault::Attestation);
        }
        Ok(Self {
            review: review.clone(),
            pairs,
            who,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Disposition {
    Persist,
    Reclassify,
    Split,
    Merge,
    Realign,
    Rekey,
    NewJunction,
    Retire,
    Revive,
    Unresolved,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    pub old: Vec<LinkId>,
    pub new: Vec<LinkId>,
    /// An identity event and a class change may occur together.
    pub dispositions: BTreeSet<Disposition>,
}

type Adjacency = BTreeMap<LinkId, Vec<usize>>;
struct CandidateGraph<'a> {
    a: &'a Survey,
    b: &'a Survey,
    edges: Vec<Edge>,
    old: Adjacency,
    new: Adjacency,
}

fn reciprocal(x: &Alternative) -> bool {
    if cfg!(feature = "mut-replay-one-sided") && x.old_milli >= 900 && x.new_milli < 900 {
        eprintln!("MUTANT_ACTIVATED: mut-replay-one-sided (accepted asymmetric coverage)");
        return true;
    }
    x.old_milli >= 900 && x.new_milli >= 900
}

fn exposed(
    report: &mut LineageReport,
    survey: &Survey,
    adj: &Adjacency,
    edges: &[Edge],
    old: bool,
) {
    let dest = if old {
        &mut report.uncovered
    } else {
        &mut report.target_uncovered
    };
    for (&id, line) in &survey.links {
        let spans = adj
            .get(&id)
            .into_iter()
            .flatten()
            .flat_map(|&i| {
                let x = &edges[i].alt;
                if old { &x.source } else { &x.target }
            })
            .copied()
            .collect();
        let gaps = geometry::gaps(line.full().end, spans);
        if !gaps.is_empty() {
            dest.insert(id, gaps);
        }
    }
}

impl<'a> CandidateGraph<'a> {
    fn build(a: &'a Survey, b: &'a Survey, report: &mut LineageReport) -> Self {
        let edges = geometry::edges(&a.links, &b.links);
        let mut old = Adjacency::new();
        let mut new = Adjacency::new();
        for (i, e) in edges.iter().enumerate() {
            old.entry(e.alt.old).or_default().push(i);
            new.entry(e.alt.new).or_default().push(i);
        }
        exposed(report, a, &old, &edges, true);
        exposed(report, b, &new, &edges, false);
        Self {
            a,
            b,
            edges,
            old,
            new,
        }
    }

    fn one(&self, i: usize) -> Option<&Fit> {
        let e = &self.edges[i];
        let fit = e.whole.as_ref()?;
        let (a, b) = (&self.a.links[&e.alt.old], &self.b.links[&e.alt.new]);
        let head = a.ends();
        let mut tail = b.ends();
        if fit.direction == Orientation::Reversed {
            tail.reverse();
        }
        if !reciprocal(&e.alt)
            || a.shape_is_loop() != b.shape_is_loop()
            || (0..2).any(|j| self.a.incidence[&head[j]] != self.b.incidence[&tail[j]])
        {
            return None;
        }
        Some(fit)
    }

    /// Walk all competing support, including short pieces of a split.
    /// A partial crossing that could not support either side cannot
    /// join two otherwise independent components through a junction.
    fn component(
        &self,
        seed: LinkId,
        seen: &mut BTreeSet<LinkId>,
    ) -> (Vec<LinkId>, Vec<LinkId>, Vec<usize>) {
        let mut work = vec![seed];
        let mut left = BTreeSet::new();
        let mut right = BTreeSet::new();
        let mut ids = Vec::new();
        let relevant = |i: usize| {
            let e = &self.edges[i];
            e.part.is_some()
                || e.whole.is_some()
                || e.alt.old_milli >= 300
                || e.alt.new_milli >= 300
        };
        while let Some(id) = work.pop() {
            if !seen.insert(id) {
                continue;
            }
            left.insert(id);
            for &i in self.old.get(&id).into_iter().flatten() {
                if !relevant(i) {
                    continue;
                }
                ids.push(i);
                let j = self.edges[i].alt.new;
                if right.insert(j) {
                    for &k in &self.new[&j] {
                        if relevant(k) {
                            work.push(self.edges[k].alt.old);
                        }
                    }
                }
            }
        }
        ids.sort_unstable();
        (left.into_iter().collect(), right.into_iter().collect(), ids)
    }

    /// Partition the longer carrier at exactly shared station boundaries.
    /// The short links must meet at the same anchor, in the direction in
    /// which they are traversed. Proximity alone cannot create a junction.
    fn partition(&self, ids: &[usize], split: bool) -> Option<Vec<usize>> {
        let (long, short) = if split {
            (self.a, self.b)
        } else {
            (self.b, self.a)
        };
        let mut portions = Vec::new();
        let mut whole = None;
        for &i in ids {
            let e = &self.edges[i];
            let p = e.part.as_ref()?;
            let (x, y, r, t) = if split {
                (e.alt.old, e.alt.new, p.source, p.target)
            } else {
                (e.alt.new, e.alt.old, p.target, p.source)
            };
            let line = &short.links[&y];
            if t != line.full() || line.shape_is_loop() {
                return None;
            }
            whole = Some(&long.links[&x]);
            let mut anchors = line.ends();
            if p.direction == Orientation::Reversed {
                anchors.reverse()
            }
            portions.push((r, i, anchors));
        }
        let line = whole?;
        portions.sort_unstable();
        let first = portions.first()?;
        let last = portions.last()?;
        if line.shape_is_loop()
            || first.0.start != 0
            || last.0.end != line.full().end
            || long.incidence[&line.ends()[0]] != short.incidence[&first.2[0]]
            || long.incidence[&line.ends()[1]] != short.incidence[&last.2[1]]
            || portions
                .windows(2)
                .any(|p| p[0].0.end != p[1].0.start || p[0].2[1] != p[1].2[0])
        {
            return None;
        }
        Some(portions.into_iter().map(|p| p.1).collect())
    }

    fn record(
        &self,
        i: usize,
        fit: &Fit,
        evidence: LineageEvidence,
        r: &mut LineageReport,
        c: &mut Component,
    ) -> Result<(), Fault> {
        let x = &self.edges[i].alt;
        let (a, b) = (&self.a.links[&x.old], &self.b.links[&x.new]);
        let residual_mm = i128::from(fit.target.length()) - i128::from(fit.source.length());
        let assignment = Assignment {
            old: a.version,
            new: b.version,
            source: fit.source,
            target: fit.target,
            direction: fit.direction,
            knots: fit.knots.clone(),
            residual_mm,
            evidence,
        };
        // A station break can move even at constant total length.
        let revised = fit.distance != 0
            || fit
                .knots
                .windows(2)
                .any(|p| p[1][0] - p[0][0] != p[1][1].abs_diff(p[0][1]));
        if revised {
            if a.version.geometry_version == b.version.geometry_version {
                return Err(Fault::Geometry);
            }
            emit(
                r,
                c,
                x.old,
                LineageKind::Realign {
                    hausdorff_mm: fit.distance,
                },
                evidence,
            );
        }
        for (span, s) in a.ranges() {
            let Some(span) = span.intersect(fit.source) else {
                continue;
            };
            let (u, v) = (assignment.offset(span.start), assignment.offset(span.end));
            let moved = ChainageInterval {
                start: u.min(v),
                end: u.max(v),
            };
            for (dest, t) in b.ranges() {
                if dest.intersect(moved).is_some() && s.net != t.net {
                    let class = |value: &Option<String>| {
                        NetClass::from_narn_code(value.as_deref().unwrap_or(""))
                    };
                    emit(
                        r,
                        c,
                        x.old,
                        LineageKind::Reclassify {
                            from_net: class(&s.net),
                            to_net: class(&t.net),
                        },
                        evidence,
                    );
                }
            }
        }
        r.assignments.entry(x.old).or_default().push(assignment);
        Ok(())
    }

    fn single(
        &self,
        i: usize,
        fit: &Fit,
        r: &mut LineageReport,
        c: &mut Component,
        attested: Option<LineageEvidence>,
    ) -> Result<(), Fault> {
        let x = &self.edges[i].alt;
        let evidence = attested.unwrap_or(LineageEvidence::Auto {
            coverage_milli: x.old_milli.min(x.new_milli),
            hausdorff_mm: fit.distance,
        });
        let left = &self.a.links[&x.old].sections;
        let right = &self.b.links[&x.new].sections;
        let kind = match (left.as_slice(), right.as_slice()) {
            ([s], [t])
                if !r.overall.kill_net_2
                    && !self.b.keys.contains(&s.key)
                    && !self.a.keys.contains(&t.key) =>
            {
                LineageKind::Rekey {
                    old: SourceKey {
                        release: self.a.lines.clone(),
                        key: NativeKey::FraArc(s.key),
                    },
                    new: SourceKey {
                        release: self.b.lines.clone(),
                        key: NativeKey::FraArc(t.key),
                    },
                }
            }
            _ => LineageKind::Persist,
        };
        emit(r, c, x.old, kind, evidence);
        self.record(i, fit, evidence, r, c)
    }

    fn try_auto(
        &self,
        ids: &[usize],
        r: &mut LineageReport,
        c: &mut Component,
    ) -> Result<bool, Fault> {
        if let [i] = ids
            && let Some(fit) = self.one(*i)
        {
            self.single(*i, fit, r, c, None)?;
            return Ok(true);
        }
        if cfg!(feature = "mut-replay-first-candidate")
            && ids.len() > 1
            && c.old.len() == 1
            && let Some((i, fit)) = ids.iter().find_map(|&i| self.one(i).map(|f| (i, f)))
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-replay-first-candidate (discarded competing assignments)"
            );
            self.single(i, fit, r, c, None)?;
            return Ok(true);
        }
        let split = c.old.len() == 1;
        if ids.len() < 2 || (!split && c.new.len() != 1) {
            return Ok(false);
        }
        let Some(order) = self.partition(ids, split) else {
            return Ok(false);
        };
        let pieces: Vec<_> = order.iter().map(|&i| &self.edges[i]).collect();
        let distance = pieces
            .iter()
            .filter_map(|e| e.part.as_ref().map(|p| p.distance))
            .max()
            .ok_or(Fault::Geometry)?;
        let proof = LineageEvidence::Auto {
            coverage_milli: 1000,
            hausdorff_mm: distance,
        };
        if split {
            let children = pieces.iter().map(|e| e.alt.new).collect();
            emit(r, c, c.old[0], LineageKind::Split { children }, proof);
        } else {
            let parents = pieces.iter().map(|e| e.alt.old).collect();
            emit(r, c, c.new[0], LineageKind::Merge { parents }, proof);
        }
        for (j, &i) in order.iter().enumerate() {
            let fit = self.edges[i].part.as_ref().ok_or(Fault::Geometry)?;
            if split && j > 0 {
                let id = self.edges[i].alt.new;
                let at =
                    self.b.links[&id].ends()[usize::from(fit.direction == Orientation::Reversed)];
                if self.b.incidence[&at] > 2 {
                    emit(r, c, id, LineageKind::NewJunction { at }, proof);
                }
            }
            self.record(i, fit, proof, r, c)?;
        }
        Ok(true)
    }

    fn review(&self, c: &Component) -> Review {
        let mut alternatives: Vec<_> = c
            .old
            .iter()
            .flat_map(|id| self.old.get(id).into_iter().flatten())
            .map(|&i| self.edges[i].alt.clone())
            .collect();
        alternatives.sort_by_key(|x| (x.distance_mm.unwrap_or(u32::MAX), x.new, x.old));
        let new: BTreeSet<_> = alternatives.iter().map(|x| x.new).collect();
        Review {
            pair: [self.a.set, self.b.set],
            old: c.old.clone(),
            new: new.into_iter().collect(),
            alternatives,
        }
    }

    fn select(
        &self,
        selection: &Selection,
        ids: &[usize],
        r: &mut LineageReport,
        c: &mut Component,
    ) -> Result<(), Fault> {
        let s = selection;
        if s.review != self.review(c) {
            return Err(Fault::Attestation);
        }
        let evidence = LineageEvidence::Attested {
            who: s.who,
            session_lane: LicenceLane::Open,
        };
        for (&id, &chosen) in &s.pairs {
            let i = *ids
                .iter()
                .find(|&&i| self.edges[i].alt.old == id && self.edges[i].alt.new == chosen)
                .ok_or(Fault::Attestation)?;
            self.single(
                i,
                self.one(i).ok_or(Fault::Attestation)?,
                r,
                c,
                Some(evidence),
            )?;
        }
        Ok(())
    }
}

/// Hausdorff distance to the empty successor set is positive infinity.
/// The schema has a u32 distance. Reserve its maximum for this case
/// only, never as a measured alignment or a passing bound.
pub const NO_SUCCESSOR: u32 = u32::MAX;

fn emit(
    r: &mut LineageReport,
    c: &mut Component,
    link: LinkId,
    kind: LineageKind,
    evidence: LineageEvidence,
) {
    c.dispositions.insert(match &kind {
        LineageKind::Persist => Disposition::Persist,
        LineageKind::Rekey { .. } => Disposition::Rekey,
        LineageKind::Split { .. } => Disposition::Split,
        LineageKind::Merge { .. } => Disposition::Merge,
        LineageKind::Realign { .. } => Disposition::Realign,
        LineageKind::Reclassify { .. } => Disposition::Reclassify,
        LineageKind::NewJunction { .. } => Disposition::NewJunction,
        LineageKind::Retire => Disposition::Retire,
        LineageKind::Revive => Disposition::Revive,
    });
    r.events.push(LineageEvent {
        link,
        kind,
        evidence,
        time: r.time.clone(),
        release: r.time.first_known.first_with.clone(),
    });
}

pub(super) fn resolve(
    r: &mut LineageReport,
    a: &Survey,
    b: &Survey,
    choices: &[Selection],
) -> Result<(), Fault> {
    let graph = CandidateGraph::build(a, b, r);
    let mut selected = BTreeMap::new();
    for s in choices {
        let first = *s.pairs.keys().next().ok_or(Fault::Attestation)?;
        if selected.insert(first, s).is_some() {
            return Err(Fault::Attestation);
        }
    }
    let mut seen = BTreeSet::new();
    // Resolve coverage on the union. Several short contacts together can
    // exceed 30%, even when none can independently explain a link.
    let retired: Vec<_> = r
        .uncovered
        .iter()
        .filter_map(|(&id, gaps)| {
            let len = a.links[&id].full().end;
            let lost: u64 = gaps.iter().map(|g| g.length()).sum();
            let covered = (u128::from(len - lost) * 1000 / u128::from(len)) as u16;
            (covered < 300).then_some((id, covered))
        })
        .collect();
    for (id, covered) in retired {
        let mut c = Component {
            old: vec![id],
            new: vec![],
            dispositions: BTreeSet::new(),
        };
        seen.insert(id);
        emit(
            r,
            &mut c,
            id,
            LineageKind::Retire,
            LineageEvidence::Auto {
                coverage_milli: covered,
                hausdorff_mm: NO_SUCCESSOR,
            },
        );
        r.components.push(c);
    }
    for &id in a.links.keys() {
        if seen.contains(&id) {
            continue;
        }
        let (old, new, ids) = graph.component(id, &mut seen);
        let mut c = Component {
            old,
            new,
            dispositions: BTreeSet::new(),
        };
        if !graph.try_auto(&ids, r, &mut c)? {
            if let Some(s) = selected.remove(&id) {
                graph.select(s, &ids, r, &mut c)?;
            } else {
                c.dispositions.insert(Disposition::Unresolved);
                r.human_queue.push(graph.review(&c));
            }
        }
        r.components.push(c);
    }
    if !selected.is_empty() {
        return Err(Fault::Attestation);
    }
    for c in &r.components {
        for &d in &c.dispositions {
            *r.counts.entry(d).or_default() += 1;
        }
    }
    Ok(())
}
