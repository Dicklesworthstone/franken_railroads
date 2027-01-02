//! A4. Issue identifiers in source namespaces. A common mark, a common
//! holding company and even a control decision are not identity edges.
use std::collections::{BTreeMap, BTreeSet};

use frr_claim::Membership;
use frr_core::{ContentHash, time::CivilDate};
use frr_ingest::{
    CanonicalTable,
    form55::{Monthly, ReportingSystemMonth},
};
use frr_net_schema::{
    ClaimId, GroupRollup, InstrumentRef, Jurisdiction, LegalEntityRef, MarkAlias, NetTime, Party,
    PartyId, PartyRelation, ReleaseId, ReportingMark, TimeBound, Timed,
};

use super::Cut;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    MissingIdentity,
    Collision,
    UnknownParty,
    SelfRelation,
    WrongSource,
    WrongMonth,
    MissingObservation,
    ChangedTable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub time: NetTime,
    pub claim: ClaimId,
    /// Supplied by the source authority. Never inferred from an HQ county.
    pub country: Jurisdiction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlDecision {
    pub entity: LegalEntityRef,
    pub name: String,
    pub instrument: InstrumentRef,
    pub observation: Observation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    Known(PartyId),
    Unresolved,
    Conflicted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub resolution: Resolution,
    pub evidence: BTreeSet<ClaimId>,
}

#[derive(Default)]
pub struct Parties {
    keys: BTreeMap<PartyId, ContentHash>,
    members: BTreeMap<PartyId, Party>,
    // The release whose vocabulary is being interpreted can differ from
    // the evidence vintage, e.g. a later determination about an old mark.
    aliases: BTreeMap<ReleaseId, BTreeMap<ReportingMark, Vec<MarkAlias>>>,
    groups: Vec<GroupRollup>,
    relations: Vec<(PartyId, Timed<PartyRelation>, ClaimId)>,
    decisions: BTreeMap<PartyId, Vec<ControlDecision>>,
}

fn label(s: &str) -> bool {
    !matches!(s.trim(), "" | "Not Assigned" | "Unassigned")
}

fn month(row: &ReportingSystemMonth, time: &NetTime) -> Result<(), Fault> {
    let (year, month) = (i32::from(row.year), row.month);
    let date = |y, m| {
        CivilDate::new(y, m, 1)
            .and_then(|d| d.start_of_day())
            .map(TimeBound::Exact)
            .map_err(|_| Fault::WrongMonth)
    };
    let end = if month == 12 {
        date(year + 1, 1)?
    } else {
        date(year, month.checked_add(1).ok_or(Fault::WrongMonth)?)?
    };
    let window = time.valid.window;
    if window.start() != date(year, month)? || window.end() != end {
        return Err(Fault::WrongMonth);
    }
    Ok(())
}

impl Parties {
    pub fn get(&self, id: PartyId) -> Option<&Party> {
        self.members.get(&id)
    }
    pub fn groups(&self) -> &[GroupRollup] {
        &self.groups
    }
    pub fn relations(&self) -> &[(PartyId, Timed<PartyRelation>, ClaimId)] {
        &self.relations
    }
    pub fn decisions(&self, party: PartyId) -> &[ControlDecision] {
        self.decisions.get(&party).map_or(&[], Vec::as_slice)
    }

    fn mint(
        &mut self,
        domain: &str,
        code: &str,
        name: &str,
        observation: &Observation,
    ) -> Result<PartyId, Fault> {
        if !label(code) {
            return Err(Fault::MissingIdentity);
        }
        let country = observation.country;
        let mut bytes = b"frr.A4.party.v1\0".to_vec();
        bytes.push(country.code());
        // A reassigned FRA code must not fuse different named respondents.
        // A docket, in contrast, identifies its legal entity independently
        // of how a particular order spells that entity's name.
        let qualifier = if domain == "FRA reporting code" {
            name
        } else {
            ""
        };
        for s in [domain, code, qualifier] {
            bytes.extend((s.len() as u64).to_be_bytes());
            bytes.extend(s.as_bytes());
        }
        let key = ContentHash::hash(&bytes);
        let id = PartyId::new_checked(u64::from_be_bytes(
            key.as_bytes()[..8].try_into().expect("eight bytes"),
        ));
        if self.keys.get(&id).is_some_and(|k| *k != key) {
            return Err(Fault::Collision);
        }
        self.keys.insert(id, key);
        let p = self.members.entry(id).or_insert_with(|| Party {
            id,
            country,
            names: vec![],
            marks: vec![],
            relations: vec![],
            legal_entity: None,
        });
        if label(name) {
            let value = Timed {
                value: name.to_owned(),
                time: observation.time.clone(),
            };
            if !p.names.contains(&value) {
                p.names.push(value)
            }
        }
        Ok(id)
    }

    /// Form 55 is a reporting population. Country, dated evidence and
    /// filing row are needed together. No claim extends beyond its month.
    pub fn from_form55(
        table: &CanonicalTable<Monthly>,
        observations: &BTreeMap<ReportingSystemMonth, Observation>,
    ) -> Result<Self, Fault> {
        if !table.verify() {
            return Err(Fault::ChangedTable);
        }
        let mut out = Self::default();
        let mut ordered = table.rows.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|r| &r.support);
        if ordered
            .windows(2)
            .any(|pair| pair[0].support == pair[1].support)
        {
            return Err(Fault::ChangedTable);
        }
        for row in ordered {
            let obs = observations
                .get(&row.support)
                .ok_or(Fault::MissingObservation)?;
            if obs.time.first_known.first_with.source.as_str() != "SRC-US-028" {
                return Err(Fault::WrongSource);
            }
            month(&row.support, &obs.time)?;
            out.reporting(row, obs)?;
        }
        Ok(out)
    }

    fn reporting(&mut self, row: &Monthly, obs: &Observation) -> Result<(), Fault> {
        let mut railroad = |code: &str, name: Option<&str>| {
            let party = self.mint("FRA reporting code", code, name.unwrap_or(""), obs)?;
            self.alias(
                obs.time.first_known.first_with.clone(),
                MarkAlias {
                    mark: ReportingMark(code.to_owned()),
                    party,
                    time: obs.time.clone(),
                    evidence: obs.claim,
                },
            )?;
            Ok::<_, Fault>(party)
        };
        let child = railroad(&row.support.railroad, row.railroad_name.as_deref())?;
        let parent = match row.parent_code.as_deref().filter(|s| label(s)) {
            Some(code) => railroad(code, row.parent_name.as_deref())?,
            None => child,
        };
        if parent != child {
            self.relate(parent, PartyRelation::ParentOf(child), obs)?;
            self.relate(child, PartyRelation::SubsidiaryOf(parent), obs)?;
        }
        // In the 6 Year View this column is a name, not a code. It can
        // support grouping, never an alias to a railroad of the same name.
        if let Some(name) = row.holding_company.as_deref().filter(|s| label(s)) {
            let group = self.mint("FRA holding company", name, name, obs)?;
            let members = BTreeSet::from([parent, child])
                .into_iter()
                .map(|value| Timed {
                    value,
                    time: obs.time.clone(),
                })
                .collect();
            self.groups.push(GroupRollup {
                group,
                members,
                evidence: obs.claim,
            });
        }
        Ok(())
    }

    pub fn control(&mut self, decision: ControlDecision) -> Result<PartyId, Fault> {
        if decision
            .observation
            .time
            .first_known
            .first_with
            .source
            .as_str()
            != "SRC-US-071"
        {
            return Err(Fault::WrongSource);
        }
        let id = self.mint(
            "STB legal entity",
            &decision.entity.0,
            &decision.name,
            &decision.observation,
        )?;
        self.members
            .get_mut(&id)
            .ok_or(Fault::UnknownParty)?
            .legal_entity = Some(decision.entity.clone());
        self.decisions.entry(id).or_default().push(decision);
        Ok(id)
    }

    pub fn relate(
        &mut self,
        id: PartyId,
        relation: PartyRelation,
        obs: &Observation,
    ) -> Result<(), Fault> {
        let other = match relation {
            PartyRelation::ParentOf(p)
            | PartyRelation::SubsidiaryOf(p)
            | PartyRelation::SuccessorOf(p)
            | PartyRelation::AffiliateOf(p) => p,
        };
        if id == other {
            return Err(Fault::SelfRelation);
        }
        if !self.members.contains_key(&other) {
            return Err(Fault::UnknownParty);
        }
        let party = self.members.get_mut(&id).ok_or(Fault::UnknownParty)?;
        let item = Timed {
            value: relation,
            time: obs.time.clone(),
        };
        if !party.relations.contains(&item) {
            party.relations.push(item.clone());
        }
        self.relations.push((id, item, obs.claim));
        Ok(())
    }

    pub fn alias(&mut self, namespace: ReleaseId, alias: MarkAlias) -> Result<(), Fault> {
        if !label(&alias.mark.0) {
            return Err(Fault::MissingIdentity);
        }
        let party = self
            .members
            .get_mut(&alias.party)
            .ok_or(Fault::UnknownParty)?;
        let mark = Timed {
            value: alias.mark.clone(),
            time: alias.time.clone(),
        };
        if !party.marks.contains(&mark) {
            party.marks.push(mark)
        }
        self.aliases
            .entry(namespace)
            .or_default()
            .entry(alias.mark.clone())
            .or_default()
            .push(alias);
        Ok(())
    }

    pub fn resolve(&self, namespace: &ReleaseId, mark: &ReportingMark, cut: Cut<'_>) -> Finding {
        let mut ids = BTreeSet::new();
        let mut evidence = BTreeSet::new();
        let mut uncertain = false;
        let mut conflict = false;
        let aliases = self
            .aliases
            .get(namespace)
            .and_then(|index| index.get(mark));
        for a in aliases.into_iter().flatten().filter(|a| cut.known(&a.time)) {
            match cut.at(&a.time) {
                Membership::Inactive => continue,
                Membership::Unresolved => uncertain = true,
                Membership::Conflicted => conflict = true,
                Membership::Holds => {
                    ids.insert(a.party);
                }
            }
            evidence.insert(a.evidence);
        }
        if cfg!(feature = "mut-rights-merge-marks") && ids.len() > 1 {
            eprintln!("MUTANT_ACTIVATED: mut-rights-merge-marks (collapse shared mark)");
            ids = BTreeSet::from([ids.pop_first().expect("multiple holders")]);
        }
        let resolution = if conflict || ids.len() > 1 {
            Resolution::Conflicted
        } else if !uncertain && let Some(&id) = ids.first() {
            Resolution::Known(id)
        } else {
            Resolution::Unresolved
        };
        Finding {
            resolution,
            evidence,
        }
    }
}
