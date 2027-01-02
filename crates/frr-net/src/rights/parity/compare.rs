//! Reproduce exactly the addresses of the filing. Absence of a filed
//! quantity is distinct from a zero, including a wholly blank province.
use super::*;
use frr_ingest::r1::{Miles, OperatingClass, Schedule, Scope};

fn absolute(x: Rational) -> Result<Rational, Fault> {
    if x < Rational::ZERO {
        Ok(Rational::ZERO.checked_sub(x)?)
    } else {
        Ok(x)
    }
}

impl Cell {
    fn new(amount: r1::Cell, unsupported: Option<Unsupported>) -> Result<Self, Fault> {
        let filed = amount
            .map(|m| m.as_whole().ok_or(Fault::Filing))
            .transpose()?;
        let unsupported = if filed.is_none() {
            Some(Unsupported::BlankFiling)
        } else {
            unsupported
        };
        Ok(Self {
            filed,
            mapped: Rational::ZERO,
            unavailable: Rational::ZERO,
            difference: None,
            unexplained: None,
            classes: BTreeSet::new(),
            unsupported,
            threshold: None,
        })
    }

    fn finish(&mut self, threshold: bool, gap: i64) -> Result<(), Fault> {
        if threshold {
            self.threshold = Some(Verdict::Unsupported)
        }
        let Some(filed) = self.filed else {
            return Ok(());
        };
        let baseline = Rational::from_integer(i128::from(filed));
        if gap != 0 {
            self.classes.insert(Class::VintageGap);
        }
        // A missing NARN field is not a measured zero. Keep the filed
        // quantity and diagnostic sum visible but decline a numeric verdict.
        if self.unsupported.is_some() {
            return Ok(());
        }
        let raw = self.mapped.checked_sub(baseline)?;
        self.difference = Some(raw);
        let adjusted = if self.unavailable > Rational::ZERO
            && cfg!(feature = "mut-rights-unexplained-coverage")
        {
            eprintln!("MUTANT_ACTIVATED: mut-rights-unexplained-coverage (unclassified gap)");
            raw
        } else {
            if self.unavailable > Rational::ZERO {
                self.classes.insert(Class::UnavailableCoverage);
            }
            raw.checked_add(self.unavailable)?
        };
        self.unexplained = Some(adjusted);
        if adjusted != Rational::ZERO {
            self.classes.insert(Class::Unexplained);
        }
        // Use the full precision residual. A strictly positive error against
        // a filed zero fails. A zero over zero is not a percentage.
        if threshold {
            self.threshold = Some(
                if absolute(adjusted)?.checked_mul(Rational::from_integer(20))? > baseline {
                    Verdict::Fail
                } else if filed == 0 {
                    Verdict::Unsupported
                } else {
                    Verdict::WithinTarget
                },
            );
        }
        Ok(())
    }
}

fn cells(request: &Request<'_>) -> Result<BTreeMap<Address, Cell>, Fault> {
    let mut result = BTreeMap::new();
    for row in &request.filing.rows {
        let (area, first, fields): (_, _, &[Option<Miles>]) = match &row.schedule {
            Schedule::S700(t) => (
                match t.scope {
                    Scope::System => Area::System,
                    Scope::IncludedCanada => Area::IncludedCanada,
                },
                'c',
                &t.c_to_i,
            ),
            Schedule::S702(s) => (
                s.region()
                    .map_err(|_| Fault::Filing)?
                    .map_or(Area::AllStates, |code| Area::State(code.to_owned())),
                'b',
                &s.b_to_i,
            ),
        };
        for (column, amount) in (first..='i').zip(fields) {
            let address = Address {
                area: area.clone(),
                line: row.line,
                column,
            };
            let gap = match &row.schedule {
                Schedule::S700(t)
                    if matches!(
                        t.class,
                        OperatingClass::Proprietary
                            | OperatingClass::Lease
                            | OperatingClass::ContingentRent
                    ) =>
                {
                    Some(Unsupported::NoSourceField)
                }
                // Mapping a full joint span to a particular 1J detail line
                // requires an independently identified joint instrument.
                Schedule::S700(t)
                    if t.scope == Scope::System && t.class == OperatingClass::Joint =>
                {
                    Some(Unsupported::JointAllocation)
                }
                Schedule::S702(_) if matches!(column, 'c' | 'd' | 'e' | 'i') => {
                    Some(Unsupported::NoSourceField)
                }
                _ => None,
            };
            let mut cell = Cell::new(*amount, gap)?;
            if gap == Some(Unsupported::NoSourceField) {
                cell.classes.insert(Class::OperatingClass);
            }
            if gap == Some(Unsupported::JointAllocation) {
                cell.classes.insert(Class::JointShare);
            }
            if address.schedule() == 700 && matches!(column, 'd' | 'e') {
                cell.classes.insert(Class::MainTracks);
            }
            if result.insert(address, cell).is_some() {
                return Err(Fault::Filing);
            }
        }
    }
    Ok(result)
}

fn verdict(report: &mut Report) -> Result<(), Fault> {
    let mut state_failed = false;
    let mut system_failed = false;
    let mut incomplete = false;
    let mut net = Rational::ZERO;
    let mut total = Rational::ZERO;
    for (a, c) in &mut report.cells {
        c.finish(a.threshold(), report.vintage_gap_ms)?;
        let Some(target) = c.threshold else { continue };
        incomplete |= target == Verdict::Unsupported;
        if a.area == Area::System {
            system_failed = target == Verdict::Fail;
        } else {
            state_failed |= target == Verdict::Fail;
            if let (Some(data), Some(baseline)) = (c.unexplained, c.filed) {
                report.absolute_state_miles =
                    report.absolute_state_miles.checked_add(absolute(data)?)?;
                net = net.checked_add(data)?;
                total = total.checked_add(Rational::from_integer(i128::from(baseline)))?;
            }
        }
    }
    if cfg!(feature = "mut-rights-pool-states") && state_failed {
        eprintln!("MUTANT_ACTIVATED: mut-rights-pool-states (pool offsetting state errors)");
        state_failed = absolute(net)?.checked_mul(Rational::from_integer(20))? > total;
    }
    report.verdict = if system_failed || state_failed {
        Verdict::Fail
    } else if incomplete {
        Verdict::Unsupported
    } else {
        Verdict::WithinTarget
    };
    Ok(())
}

pub(super) fn report(
    request: &Request<'_>,
    network: &Observed<'_>,
    first: UtcMillis,
    count: usize,
    admitted: bool,
) -> Result<Report, Fault> {
    if !network.lines.verify()
        || !network.nodes.verify()
        || coverage::COUNTRIES.iter().any(|c| {
            network
                .coverage
                .rows
                .get(c)
                .is_none_or(|row| &row.lines != network.release || row.country != *c)
        })
    {
        return Err(Fault::UnboundCoverage);
    }
    let mut out = Report {
        filing: request.filing.rows[0].filing.clone(),
        authority: request.roster.authority,
        bindings: request
            .roster
            .bindings
            .iter()
            .filter(|b| b.from <= request.roster.year_end && request.roster.year_end < b.until)
            .cloned()
            .collect(),
        joint: request.allocation.joint.clone(),
        release: network.release.clone(),
        capture: network.capture,
        vintage_gap_ms: network.capture[0]
            .checked_sub(first)
            .map_err(|_| Fault::Arithmetic)?,
        admitted_narn: admitted,
        identities: count,
        cells: cells(request)?,
        diagnostics: Vec::new(),
        excluded: BTreeMap::new(),
        unavailable: Vec::new(),
        absolute_state_miles: Rational::ZERO,
        verdict: Verdict::Unsupported,
    };
    mapping::map(request, network, &mut out)?;
    verdict(&mut out)?;
    Ok(out)
}
