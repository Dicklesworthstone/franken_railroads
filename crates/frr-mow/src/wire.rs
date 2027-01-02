//! Versioned identities for the kernel adapter and the work ledger.
//! All lengths are big-endian u64s. Lists preserve their declared order.
use super::*;

fn count(out: &mut Vec<u8>, n: usize) {
    out.extend((n as u64).to_be_bytes());
}
fn scope(out: &mut Vec<u8>, network: TwinVersionRef, spans: &[SpanRef]) {
    out.extend(network.seq.to_be_bytes());
    out.extend(network.root.to_bytes());
    count(out, spans.len());
    for &span in spans {
        let b = span.canonical_bytes();
        count(out, b.len());
        out.extend(b);
    }
}
fn evidence(out: &mut Vec<u8>, e: EvidenceRef) {
    out.extend(e.id.get().to_be_bytes());
    out.extend(e.version.to_be_bytes());
}
fn qty(out: &mut Vec<u8>, q: Qty) {
    out.extend(q.amount.to_be_bytes());
    out.extend(q.unit.id().get().to_be_bytes());
}

impl WorkWindow {
    pub fn digest(&self) -> ContentHash {
        let mut out = b"frr.mow.window.v1\0".to_vec();
        out.extend(self.id.to_bytes());
        out.extend(self.scope.to_bytes());
        scope(&mut out, self.network_version, &self.affected_spans);
        out.extend(self.requested.start.to_bytes());
        out.extend(self.requested.end.to_bytes());
        for n in [self.minimum_work_ms, self.setup_ms, self.release_ms] {
            out.extend(n.to_be_bytes());
        }
        count(&mut out, self.gang.crafts.len());
        for &(craft, n) in &self.gang.crafts {
            out.extend(craft.to_be_bytes());
            out.push(n);
        }
        count(&mut out, self.gang.equipment.len());
        for v in &self.gang.equipment {
            out.extend(v.to_be_bytes());
        }
        count(&mut out, self.gang.qualification.len());
        for &q in &self.gang.qualification {
            evidence(&mut out, q);
        }
        count(&mut out, self.prerequisites.len());
        for item in &self.prerequisites {
            match item {
                WorkPrerequisite::Window(id) => {
                    out.push(0);
                    out.extend(id.to_bytes());
                }
                WorkPrerequisite::Material { row, qty: q } => {
                    out.push(1);
                    out.extend(row.0.to_be_bytes());
                    qty(&mut out, *q);
                }
                WorkPrerequisite::Inspection(id) => {
                    out.push(2);
                    out.extend(id.0.to_be_bytes());
                }
                WorkPrerequisite::Approval(id) => {
                    out.push(3);
                    evidence(&mut out, *id);
                }
            }
        }
        out.push(u8::from(self.diversion.is_some()));
        if let Some(d) = self.diversion {
            out.extend(d.0.to_bytes());
        }
        ContentHash::hash(&out)
    }
}

fn finding(out: &mut Vec<u8>, f: FindingRef) {
    use frr_degrade::Outcome;
    out.extend(f.installation.to_bytes());
    out.extend(f.mechanism.to_bytes());
    out.extend(f.at.to_bytes());
    out.extend(f.card.to_bytes());
    out.extend(f.evidence.to_bytes());
    match f.cause {
        Outcome::Crossing { recurrence, draw } => {
            out.push(0);
            out.extend(recurrence.to_be_bytes());
            out.extend(draw.world.to_be_bytes());
            out.extend(draw.stream.get().to_be_bytes());
            out.extend(draw.entity.to_bytes());
            out.extend(draw.ordinal.to_be_bytes());
        }
        Outcome::Surface {
            growth_um,
            removed_um,
        } => {
            out.push(1);
            out.extend(growth_um.to_be_bytes());
            out.extend(removed_um.to_be_bytes());
        }
        Outcome::Work { work, effect } => {
            out.push(2);
            out.extend(work.to_bytes());
            out.extend(effect.0.to_bytes());
        }
    }
}

impl SlowOrder {
    pub fn revision(&self) -> Revision {
        use RestrictionCause::*;
        let mut out = b"frr.mow.order.v1\0".to_vec();
        out.extend(self.id.to_bytes());
        scope(&mut out, self.network_version, &self.coverage);
        out.extend(self.effective_from.to_bytes());
        out.extend(self.speed_cap_mm_per_s.to_be_bytes());
        out.extend(self.applies_to.0.to_be_bytes());
        match self.cause {
            Condition { finding: f } => {
                out.push(0);
                finding(&mut out, f);
            }
            RuleResponse { obligation } => {
                out.push(1);
                out.extend(obligation.to_bytes());
            }
            Work { window } => {
                out.push(2);
                out.extend(window.to_bytes());
            }
            Weather => out.push(3),
            Other(code) => {
                out.push(4);
                out.extend(code.to_be_bytes());
            }
        }
        match self.clearing {
            ClearingRequirement::Repair { scope } => {
                out.push(0);
                out.extend(scope.to_bytes());
            }
            ClearingRequirement::Reinspection { method } => {
                use InspectionMethod::*;
                out.push(1);
                match method {
                    UltrasonicContinuous => out.push(0),
                    UltrasonicStopAndVerify => out.push(1),
                    Visual => out.push(2),
                    Geometry => out.push(3),
                    RailSeatAutomated => out.push(4),
                    JointBar => out.push(5),
                    Registered(id) => {
                        out.push(6);
                        out.extend(id.0.to_be_bytes());
                    }
                }
            }
            ClearingRequirement::RuleResponse(id) => {
                out.push(2);
                out.extend(id.to_bytes());
            }
            ClearingRequirement::Elapsed(t) => {
                out.push(3);
                out.extend(t.to_bytes());
            }
        }
        out.extend(self.basis.to_bytes());
        Revision {
            source: self.id,
            digest: ContentHash::hash(&out),
        }
    }
}

fn category(value: MowCategory) -> u8 {
    use MowCategory::*;
    match value {
        Rail => 0,
        Ties => 1,
        Surfacing => 2,
        Ballast => 3,
        Turnout => 4,
        Bridge => 5,
        Signal => 6,
        Inspection => 7,
        Vegetation => 8,
        Other => 9,
    }
}

impl UsageEvent {
    pub fn canonical_bytes(&self) -> Vec<u8> {
        use UsageEvent::*;
        use WorkQuantityKind::*;
        let mut out = b"frr.mow.usage.v1\0".to_vec();
        let (job, id, asset, installation, kind, maintainer, quantities, at) = match self {
            WorkAttempt {
                job,
                attempt,
                asset,
                installation,
                category,
                maintainer,
                quantities,
                at,
            } => {
                out.push(0);
                (
                    job,
                    attempt.to_bytes(),
                    asset,
                    *installation,
                    category,
                    maintainer,
                    quantities.as_slice(),
                    at,
                )
            }
            WorkCompleted {
                job,
                work,
                asset,
                installation,
                category,
                maintainer,
                quantities,
                at,
            } => {
                out.push(1);
                (
                    job,
                    work.to_bytes(),
                    asset,
                    *installation,
                    category,
                    maintainer,
                    quantities.as_slice(),
                    at,
                )
            }
            Retirement {
                job,
                work,
                asset,
                installation,
                category,
                maintainer,
                at,
            } => {
                out.push(2);
                (
                    job,
                    work.to_bytes(),
                    asset,
                    Some(*installation),
                    category,
                    maintainer,
                    &[][..],
                    at,
                )
            }
        };
        out.extend(job.to_bytes());
        out.extend(id);
        out.extend(asset.to_bytes());
        out.push(u8::from(installation.is_some()));
        if let Some(key) = installation {
            out.extend(key.to_bytes());
        }
        out.push(category(*kind));
        out.extend(maintainer.to_bytes());
        count(&mut out, quantities.len());
        for q in quantities {
            out.push(match q.kind {
                Labor => 0,
                Equipment => 1,
                MaterialIssued => 2,
                MaterialReturned => 3,
                MaterialLost => 4,
                ScopeLength => 5,
                ScopeCount => 6,
            });
            qty(&mut out, q.qty);
        }
        out.extend(at.to_bytes());
        out
    }
    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}
