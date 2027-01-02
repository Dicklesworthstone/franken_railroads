//! Keep source identity through allocation. In particular, neither a
//! shared graph endpoint nor a parallel footprint authorizes collapsing links.
use super::*;
use frr_ingest::{narn, units};
use frr_net_schema::{NativeKey, NetClass};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MileageRole {
    Owned,
    Joint,
    Trackage,
}

fn endpoints(a: &NarnArc) -> (i64, i64) {
    (a.from_node.min(a.to_node), a.from_node.max(a.to_node))
}

fn source(id: &ReleaseId, arc: u32) -> SourceKey {
    SourceKey {
        release: id.clone(),
        key: NativeKey::FraArc(arc),
    }
}

fn eligible<'a>(scope: &'a Roster, key: &SourceKey, mark: &str) -> BTreeSet<&'a str> {
    scope
        .bindings
        .iter()
        .filter(|b| {
            b.mark == mark
                && b.from <= scope.year_end
                && scope.year_end < b.until
                && (b.arcs.is_empty() || b.arcs.contains(key))
        })
        .map(|b| b.respondent.as_str())
        .collect()
}

/// Resolve to at most one reporting class. Preserve a multi-mark owner
/// as joint, including when the subject also occurs in TRKRGHTS.
fn role(roster: &Roster, key: &SourceKey, arc: &NarnArc) -> (Option<MileageRole>, bool) {
    let mut ambiguous = false;
    let mut applies = |s: &String| {
        let holders = eligible(roster, key, s);
        if holders.len() != 1 {
            ambiguous = true;
            return false;
        }
        holders.contains(roster.respondent.as_str())
    };
    let owners: BTreeSet<_> = arc.owner_candidates.iter().collect();
    // Do not short circuit: a later unresolved co-owner still has to
    // appear in the attribution residual, independent of mark order.
    let mut owned = false;
    let mut trackage = false;
    for s in &owners {
        owned |= applies(s);
    }
    for s in &arc.trackage_rights {
        trackage |= applies(s);
    }
    let result = if owned {
        Some(if owners.len() > 1 {
            MileageRole::Joint
        } else {
            MileageRole::Owned
        })
    } else if trackage {
        Some(MileageRole::Trackage)
    } else {
        None
    };
    (result, ambiguous)
}

fn region(arc: &NarnArc) -> Option<String> {
    let state = arc.state.as_deref()?;
    (state.len() == 2 && state.bytes().all(|c| c.is_ascii_uppercase()))
        .then(|| format!("{}-{state}", arc.country))
}

fn location(a: &NarnArc, nodes: &BTreeMap<i64, &NarnNode>) -> bool {
    if a.country == "US"
        && a.state_fips
            .as_ref()
            .is_none_or(|s| s.len() != 2 || !s.bytes().all(|c| c.is_ascii_digit()))
    {
        return false;
    }
    // Work on the individual source arcs split at boundary nodes, not
    // the multi-state carrier links. A contrary label is never voted away.
    [a.from_node, a.to_node].into_iter().all(|id| {
        nodes.get(&id).is_some_and(|n| {
            n.country == a.country && n.state == a.state && n.state_fips == a.state_fips
        })
    })
}

#[derive(Clone, Copy)]
struct Amount {
    full: Rational,
    missing: Rational,
}
impl Amount {
    fn times(self, ratio: Rational) -> Result<Self, Fault> {
        Ok(Self {
            full: self.full.checked_mul(ratio)?,
            missing: self.missing.checked_mul(ratio)?,
        })
    }
}

fn record(cell: &mut Cell, value: Amount, role: MileageRole) -> Result<(), Fault> {
    cell.mapped = cell
        .mapped
        .checked_add(value.full.checked_sub(value.missing)?)?;
    cell.unavailable = cell.unavailable.checked_add(value.missing)?;
    cell.classes.insert(if role == MileageRole::Trackage {
        Class::OperatingClass
    } else {
        Class::RoleAmbiguity
    });
    Ok(())
}

fn cell<'a>(
    report: &'a mut Report,
    area: &Area,
    line: u16,
    column: char,
) -> Result<&'a mut Cell, Fault> {
    report
        .cells
        .get_mut(&Address {
            area: area.clone(),
            line,
            column,
        })
        .ok_or(Fault::Filing)
}

fn class_lines(area: &Area, role: MileageRole) -> &'static [u16] {
    match (*area == Area::System, role) {
        (true, MileageRole::Owned) => &[1, 11, 57],
        (true, MileageRole::Joint) => &[9, 11, 57],
        (true, MileageRole::Trackage) => &[16, 57],
        (false, MileageRole::Owned) => &[1, 3, 57],
        (false, MileageRole::Joint) => &[2, 3, 57],
        (false, MileageRole::Trackage) => &[5, 57],
    }
}

fn add700(
    report: &mut Report,
    area: Area,
    role: MileageRole,
    column: char,
    amount: Amount,
) -> Result<(), Fault> {
    let detail = class_lines(&area, role);
    for &line in detail {
        for c in [column, 'i'] {
            let target = cell(report, &area, line, c)?;
            record(target, amount, role)?;
            // S is a proxy. Crossovers and turnouts remain unmeasured.
            if column == 'f' {
                target.classes.insert(Class::OperatingClass);
            }
        }
    }
    Ok(())
}

fn add702(
    report: &mut Report,
    state: &str,
    line: u16,
    role: MileageRole,
    amount: Amount,
    share: Option<Share>,
    idle: bool,
) -> Result<(), Fault> {
    for (area, n) in [(Area::State(state.to_owned()), line), (Area::AllStates, 32)] {
        if idle {
            if role != MileageRole::Trackage {
                record(cell(report, &area, n, 'h')?, amount, role)?;
            }
            continue;
        }
        record(cell(report, &area, n, 'g')?, amount, role)?;
        match role {
            MileageRole::Owned => record(cell(report, &area, n, 'b')?, amount, role)?,
            MileageRole::Trackage => record(cell(report, &area, n, 'f')?, amount, role)?,
            MileageRole::Joint => {
                if let Some(share) = share {
                    let remainder = Rational::ONE.checked_sub(share.fraction)?;
                    record(
                        cell(report, &area, n, 'b')?,
                        amount.times(share.fraction)?,
                        role,
                    )?;
                    record(cell(report, &area, n, 'f')?, amount.times(remainder)?, role)?;
                } else {
                    for col in ['b', 'f'] {
                        let c = cell(report, &area, n, col)?;
                        c.classes.insert(Class::JointShare);
                        c.unsupported = Some(Unsupported::JointAllocation);
                    }
                }
            }
        }
    }
    Ok(())
}

fn contributions(
    arc: &NarnArc,
    net: &NetClass,
    amount: Amount,
    single: bool,
) -> Result<Vec<(char, Amount)>, Fault> {
    let mut values = Vec::new();
    match net {
        NetClass::Main => {
            if single {
                values.push(('c', amount))
            }
            if let Some(n) = arc.tracks {
                if n >= 2 {
                    values.push(('d', amount));
                }
                if n > 2 {
                    values.push((
                        'e',
                        amount.times(Rational::from_integer(i128::from(n - 2)))?,
                    ));
                }
            }
        }
        NetClass::PassingSiding => values.push(('f', amount)),
        NetClass::MajorIndustrialLead | NetClass::MinorIndustrialLead => values.push(('g', amount)),
        NetClass::Yard => values.push(('h', amount)),
        _ => {}
    }
    Ok(values)
}

fn index(arcs: &[NarnArc]) -> Result<BTreeMap<u32, &NarnArc>, Fault> {
    let mut out = BTreeMap::new();
    for a in arcs {
        let id = u32::try_from(a.arc).map_err(|_| Fault::Source)?;
        if out.insert(id, a).is_some() {
            return Err(Fault::Source);
        }
    }
    Ok(out)
}

fn number(key: &SourceKey, release: &ReleaseId) -> Result<u32, Fault> {
    if &key.release == release
        && let NativeKey::FraArc(n) = key.key
    {
        return Ok(n);
    }
    Err(Fault::Mapping)
}

fn validate(
    request: &Request<'_>,
    release: &ReleaseId,
    arcs: &BTreeMap<u32, &NarnArc>,
) -> Result<BTreeMap<u32, ClaimId>, Fault> {
    let lookup = |key: &SourceKey| {
        arcs.get(&number(key, release)?)
            .copied()
            .ok_or(Fault::Mapping)
    };
    for b in &request.roster.bindings {
        if b.from <= request.roster.year_end && request.roster.year_end < b.until {
            for key in &b.arcs {
                let arc = lookup(key)?;
                if !arc.owner_candidates.contains(&b.mark) && !arc.trackage_rights.contains(&b.mark)
                {
                    return Err(Fault::Mapping);
                }
            }
        }
    }
    for (k, s) in &request.allocation.joint {
        if !(Rational::ZERO..=Rational::ONE).contains(&s.fraction)
            || role(request.roster, k, lookup(k)?).0 != Some(MileageRole::Joint)
        {
            return Err(Fault::Mapping);
        }
    }
    let mut included = BTreeSet::new();
    let mut parallel = BTreeMap::new();
    for proof in &request.allocation.multiple_tracks {
        let a = lookup(&proof.representative)?;
        let b = lookup(&proof.parallel)?;
        let user = role(request.roster, &proof.representative, a).0;
        if endpoints(a) != endpoints(b)
            || a.country != b.country
            || a.state != b.state
            || a.net.as_deref() != Some("M")
            || a.net != b.net
            || user.is_none()
            || user != role(request.roster, &proof.parallel, b).0
        {
            return Err(Fault::Mapping);
        }
        included.insert(number(&proof.representative, release)?);
        if parallel
            .insert(number(&proof.parallel, release)?, proof.evidence)
            .is_some()
        {
            return Err(Fault::Mapping);
        }
    }
    if parallel.keys().any(|n| included.contains(n)) {
        return Err(Fault::Mapping);
    }
    Ok(parallel)
}

// Validate and consume the producer's interval union. A total without its
// pinned source support, overlapping rows, or a foreign state is not usable.
fn gaps(
    request: &Request<'_>,
    network: &Observed<'_>,
    arcs: &BTreeMap<u32, &NarnArc>,
    out: &mut Report,
) -> Result<BTreeMap<u32, u64>, Fault> {
    let bad = || Fault::UnboundCoverage;
    let mut result = BTreeMap::new();
    let mut spans = BTreeMap::<u32, Vec<SourceMeasureRange>>::new();
    for (who, residual) in &network.coverage.residuals {
        if who.respondent != out.filing.respondent {
            continue;
        }
        let mut measured = 0u64;
        for (key, span) in &residual.intervals {
            let n = number(key, network.release)?;
            let a = arcs.get(&n).ok_or_else(bad)?;
            if role(request.roster, key, a).0.is_none()
                || (region(a).as_deref() != Some(&who.state)
                    && a.state.as_deref() != Some(&who.state))
                || span.from >= span.to
                || i64::try_from(span.to.get()).map_err(|_| bad())? > a.length_mm.ok_or_else(bad)?
            {
                return Err(bad());
            }
            measured = measured.checked_add(span.length().get()).ok_or_else(bad)?;
            spans.entry(n).or_default().push(*span);
            out.unavailable.push((key.clone(), *span));
        }
        if measured != residual.unavailable_mm {
            return Err(bad());
        }
    }
    for (n, v) in &mut spans {
        v.sort();
        if v.windows(2).any(|p| p[0].to >= p[1].from) {
            return Err(bad());
        }
        result.insert(*n, v.iter().map(|s| s.length().get()).sum());
    }
    for row in network.coverage.rows.values() {
        for (key, range) in &row.coverage.uncovered {
            let n = number(key, network.release)?;
            let arc = arcs.get(&n).ok_or_else(bad)?;
            if role(request.roster, key, arc).0.is_some()
                && !spans
                    .get(&n)
                    .is_some_and(|v| v.iter().any(|r| r.from <= range.from && r.to >= range.to))
            {
                return Err(bad());
            }
        }
    }
    out.unavailable.sort();
    Ok(result)
}

fn amount(a: &NarnArc, unavailable: u64) -> Result<Amount, Fault> {
    let miles = a.miles.as_deref().ok_or(Fault::Source)?;
    let full = units::decimal(miles).map_err(|_| Fault::Source)?;
    let length = narn::miles_mm(miles).ok_or(Fault::Source)?;
    if Some(length) != a.length_mm || full < Rational::ZERO {
        return Err(Fault::Source);
    }
    // A fully missing source contributes its exact MILES. For a partial
    // gap use BD-0039's own measurement unit without rounding to miles.
    let missing = if unavailable > 0 && i64::try_from(unavailable).ok() == Some(length) {
        full
    } else {
        Rational::new(i128::from(unavailable), 1_609_344)?
    };
    if missing > full {
        return Err(Fault::UnboundCoverage);
    }
    Ok(Amount { full, missing })
}

fn missing_track_count(report: &mut Report, area: Area, role: MileageRole) -> Result<(), Fault> {
    let lines = class_lines(&area, role);
    for &line in lines {
        for c in ['d', 'e', 'i'] {
            let value = cell(report, &area, line, c)?;
            value.unsupported = Some(Unsupported::MissingTrackCount);
            value.classes.insert(Class::MainTracks);
        }
    }
    Ok(())
}

pub(super) fn map(
    request: &Request<'_>,
    network: &Observed<'_>,
    out: &mut Report,
) -> Result<(), Fault> {
    let nodes: BTreeMap<_, _> = network.nodes.rows.iter().map(|n| (n.node, n)).collect();
    if nodes.len() != network.nodes.rows.len() {
        return Err(Fault::Source);
    }
    let arcs = index(&network.lines.rows)?;
    let exceptions = validate(request, network.release, &arcs)?;
    let missing = gaps(request, network, &arcs, out)?;
    let states: BTreeMap<_, _> = out
        .cells
        .keys()
        .filter_map(|a| match &a.area {
            Area::State(s) => Some((s.clone(), a.line)),
            _ => None,
        })
        .collect();
    let mut parallel = BTreeMap::new();
    let mut measured = BTreeMap::<_, u64>::new();
    for (&n, &a) in &arcs {
        let country = coverage::country(&a.country)?;
        let total = measured.entry(country).or_default();
        let mm = u64::try_from(a.length_mm.ok_or(Fault::Source)?).map_err(|_| Fault::Source)?;
        *total = total.checked_add(mm).ok_or(Fault::Arithmetic)?;
        if a.net.as_deref() == Some("M") && !exceptions.contains_key(&n) {
            *parallel.entry(endpoints(a)).or_insert(0usize) += 1;
        }
    }
    for (&country, row) in &network.coverage.rows {
        if measured.get(&country).copied().unwrap_or(0) != row.coverage.source_arc_mm {
            return Err(Fault::UnboundCoverage);
        }
    }
    for (n, a) in arcs {
        let key = source(network.release, n);
        let raw = a.net.as_deref().unwrap_or("");
        let net = NetClass::from_narn_code(raw);
        if matches!(
            net,
            NetClass::Abandoned
                | NetClass::AbandonedRemoved
                | NetClass::Trail
                | NetClass::Unconfirmed(_)
        ) {
            *out.excluded.entry(raw.to_owned()).or_default() += 1;
            continue;
        }
        let length = amount(a, missing.get(&n).copied().unwrap_or(0))?;
        let state = region(a);
        let mut note = |class, evidence| {
            out.diagnostics.push(Diagnostic {
                arc: n,
                state: state.clone(),
                class,
                miles: length.full,
                evidence,
            })
        };
        let (holder, ambiguous) = role(request.roster, &key, a);
        if ambiguous {
            note(Class::RespondentAttribution, None)
        }
        let Some(holder) = holder else { continue };
        if holder != MileageRole::Trackage {
            note(Class::RoleAmbiguity, None)
        }
        if !matches!(a.country.as_str(), "US" | "CA") {
            note(Class::OutsideScope, None);
            continue;
        }
        let here = state
            .as_deref()
            .and_then(|s| states.get(s).map(|&line| (s, line)));
        let located = location(a, &nodes);
        if !located || state.is_none() {
            note(Class::StateAssignment, None)
        }
        if state.is_some() && here.is_none() {
            note(Class::OutsideScope, None)
        }
        let single = !exceptions.contains_key(&n);
        if net == NetClass::Main
            && (parallel.get(&endpoints(a)).copied().unwrap_or(0) > 1 || !single)
        {
            note(Class::ParallelRepresentation, exceptions.get(&n).copied());
        }
        let share = request.allocation.joint.get(&key).copied();
        if holder == MileageRole::Joint {
            note(Class::JointShare, share.map(|s| s.evidence))
        }
        if length.missing > Rational::ZERO {
            out.diagnostics.push(Diagnostic {
                arc: n,
                state: state.clone(),
                class: Class::UnavailableCoverage,
                miles: length.missing,
                evidence: None,
            });
        }
        let items = contributions(a, &net, length, single)?;
        for area in [Area::System, Area::IncludedCanada] {
            if area == Area::IncludedCanada && a.country != "CA" {
                continue;
            }
            for &(column, value) in &items {
                add700(out, area.clone(), holder, column, value)?
            }
            if net == NetClass::Main && a.tracks.is_none_or(|t| t < 1) {
                missing_track_count(out, area, holder)?
            }
        }
        let idle = net == NetClass::OutOfService;
        if !single || !(net == NetClass::Main || idle) || (idle && holder == MileageRole::Trackage)
        {
            continue;
        }
        if let Some((s, line)) = here
            && located
        {
            add702(out, s, line, holder, length, share, idle)?;
            continue;
        }
        // Keep road miles in 700. If the filing has no corresponding
        // state, don't present a partial 702 sum as a complete comparison.
        let (class, unsupported) = if located && state.is_some() {
            (Class::OutsideScope, Unsupported::Geography)
        } else {
            (Class::StateAssignment, Unsupported::NoStateAssignment)
        };
        let mut areas = vec![(Area::AllStates, 32)];
        if let Some((s, line)) = here {
            areas.push((Area::State(s.to_owned()), line));
        }
        for (area, number) in areas {
            let columns: &[char] = match (idle, holder) {
                (true, _) => &['h'],
                (false, MileageRole::Owned) => &['b', 'g'],
                (false, MileageRole::Trackage) => &['f', 'g'],
                (false, MileageRole::Joint) => &['b', 'f', 'g'],
            };
            for &c in columns {
                let value = cell(out, &area, number, c)?;
                value.classes.insert(class);
                value.unsupported = Some(unsupported);
            }
        }
    }
    Ok(())
}
