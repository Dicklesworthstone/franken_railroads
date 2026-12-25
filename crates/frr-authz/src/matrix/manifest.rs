//! Closed input schemas. The slot index comes from the registry at decode,
//! including when an upstream caller carries a different, stale class hint.
use super::*;
use serde::{Deserialize, Serialize};

const DESKS: [&str; 12] = [
    "Dispatch",
    "Yard",
    "Local",
    "Crew",
    "Power",
    "Car",
    "Operating plan",
    "Maintenance",
    "Commercial",
    "Capital",
    "Treasury",
    "Strategy",
];

/// The ids are the stable tags of the corresponding §27.8 DeskId variants.
pub fn desk_kind(name: &str) -> Option<DeskKindId> {
    DESKS
        .iter()
        .position(|label| *label == name)
        .map(|n| DeskKindId::new(n as u32))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Index {
    limits: [[Option<Rung>; 8]; 12],
    by_schema: BTreeMap<SchemaId, Binding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Binding {
    id: RegisteredOperationId,
    desk: DeskKindId,
    channel: Channel,
    forms: Vec<source::PayloadForm>,
}

impl Index {
    pub(super) fn allows(&self, desk: DeskKindId, slot: ClassSlot, rung: Rung) -> bool {
        self.limits
            .get(desk.get() as usize)
            .and_then(|row| row[slot.index()])
            .is_some_and(|top| rung <= top)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Channel {
    Simulation,
    Selector,
    Forecast,
    Advice,
    Effect,
}

impl Channel {
    fn accepts(self, q: &AuthQuery) -> bool {
        use ReleaseType::*;
        match self {
            Self::Simulation => q.mode == Mode::Sim && q.release == SimApply,
            Self::Selector => q.mode == Mode::Sim && q.release == Advice,
            Self::Forecast | Self::Advice => q.mode == Mode::Replay && q.release == Advice,
            Self::Effect => matches!(q.release, Draft | HumanApproval | Standing | ShadowLog),
        }
    }
}

/// Typed v1 values. A reference identifies a frozen input or an option on
/// the decision point. No free-form command, endpoint, or nested field map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PayloadValue {
    Reference(Digest),
    References(Vec<Digest>),
    Flag(bool),
    Integer(i64),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationPayload {
    pub schema: SchemaId,
    pub fields: BTreeMap<String, PayloadValue>,
}

impl OperationPayload {
    fn conforms(&self, form: &source::PayloadForm) -> bool {
        use source::FieldKind::*;
        self.fields.keys().all(|k| form.contains_key(k))
            && form
                .iter()
                .all(|(name, kind)| match (kind, self.fields.get(name)) {
                    (OptionalRef, None)
                    | (Ref | OptionalRef, Some(PayloadValue::Reference(_)))
                    | (Refs, Some(PayloadValue::References(_)))
                    | (Integer, Some(PayloadValue::Integer(_)))
                    | (Flag, Some(PayloadValue::Flag(_))) => true,
                    (NonemptyRefs, Some(PayloadValue::References(v))) => !v.is_empty(),
                    _ => false,
                })
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        // Only validated schema text, sorted string keys and exact scalar values.
        serde_json::to_vec(self).expect("operation payload has no fallible JSON values")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    MovementAuthority,
    MandatoryDirective,
    TrainControl,
    Route,
    SignalIndication,
    PtcData,
    ImposeSpeedRestriction,
    RemoveSpeedRestriction,
    TrackInspectionResult,
    HazmatRouting,
}

impl Act {
    pub const ALL: [Self; 10] = [
        Self::MovementAuthority,
        Self::MandatoryDirective,
        Self::TrainControl,
        Self::Route,
        Self::SignalIndication,
        Self::PtcData,
        Self::ImposeSpeedRestriction,
        Self::RemoveSpeedRestriction,
        Self::TrackInspectionResult,
        Self::HazmatRouting,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::MovementAuthority => "movement authority",
            Self::MandatoryDirective => "mandatory directive",
            Self::TrainControl => "train control",
            Self::Route => "route",
            Self::SignalIndication => "signal indication",
            Self::PtcData => "PTC data",
            Self::ImposeSpeedRestriction => "impose speed restriction",
            Self::RemoveSpeedRestriction => "remove speed restriction",
            Self::TrackInspectionResult => "track inspection result",
            Self::HazmatRouting => "hazmat routing",
        }
    }

    pub const fn limit(self) -> &'static str {
        use Act::*;
        match self {
            MovementAuthority
            | MandatoryDirective
            | TrainControl
            | ImposeSpeedRestriction
            | RemoveSpeedRestriction => "railroad designation and qualified-person responsibility",
            Route | SignalIndication => {
                "required approval or certification and railroad designation"
            }
            PtcData => {
                "required approval or certification and a prohibition in context (interception)"
            }
            TrackInspectionResult => "qualified-person responsibility and unavailable evidence",
            HazmatRouting => {
                "railroad designation, a prohibition in context and unavailable evidence"
            }
        }
    }

    fn recognize(key: &str) -> Option<Self> {
        let stem = key
            .split('/')
            .next()?
            .replace(['.', '_', '-'], " ")
            .to_ascii_lowercase();
        let act = stem.strip_suffix(" action").unwrap_or(&stem);
        match act {
            "movement" | "dispatch authority" => Some(Self::MovementAuthority),
            "control" | "real time train control" => Some(Self::TrainControl),
            "signal" => Some(Self::SignalIndication),
            "ptc" => Some(Self::PtcData),
            "speed restriction" | "speed restriction imposed" => Some(Self::ImposeSpeedRestriction),
            "restriction removal" | "speed restriction removal" | "speed restriction removed" => {
                Some(Self::RemoveSpeedRestriction)
            }
            "inspection result" => Some(Self::TrackInspectionResult),
            _ => Self::ALL
                .into_iter()
                .find(|a| a.name().eq_ignore_ascii_case(act)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefusalReason {
    pub code: RcCode,
    pub act: Option<Act>,
}

impl RefusalReason {
    fn unknown() -> Self {
        Self {
            code: rc(308),
            act: None,
        }
    }

    pub fn render(&self) -> String {
        #[cfg(feature = "mut-authz-ec5-renders-unlawful")]
        if let Some(act) = self.act {
            eprintln!("MUTANT_ACTIVATED: mut-authz-ec5-renders-unlawful (misstate exclusion)");
            return format!("RC-307. {} is prohibited by law for software.", act.name());
        }
        match self.act {
            Some(act) => format!(
                "RC-307. The project excludes {} from effects at every rung. D1 §4.2 lists {}. Returned as advice only.",
                act.name(),
                act.limit()
            ),
            None => self.code.code_string(),
        }
    }
}

impl PolicyMatrix {
    pub(super) fn bind_payload(
        &self,
        mut q: AuthQuery,
        operation: RegisteredOperationId,
        bytes: &[u8],
    ) -> Result<AuthQuery, RefusalReason> {
        let unknown = RefusalReason::unknown;
        if bytes.len() > 1_048_576 {
            return Err(unknown());
        }
        let raw: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| unknown())?;
        let obj = raw.as_object().ok_or_else(unknown)?;
        let act = ["schema", "act", "operation"]
            .iter()
            .filter_map(|k| raw.get(*k)?.as_str())
            .find_map(Act::recognize)
            .or_else(|| obj.keys().find_map(|k| Act::recognize(k)))
            .or_else(|| {
                raw.get("fields")?
                    .as_object()?
                    .keys()
                    .find_map(|k| Act::recognize(k))
            });
        if let Some(act) = act {
            return Err(RefusalReason {
                code: rc(307),
                act: Some(act),
            });
        }
        let body: OperationPayload = serde_json::from_slice(bytes).map_err(|_| unknown())?;
        // Re-encoding also rejects a repeated field (even with equal values),
        // unexpected metadata, alternate numeric spellings and unstable order.
        if body.canonical_bytes() != bytes || body.fields.is_empty() {
            return Err(unknown());
        }
        let binding = self.index.by_schema.get(&body.schema).ok_or_else(unknown)?;
        if operation != binding.id
            || q.desk != binding.desk
            || !binding.channel.accepts(&q)
            || binding
                .forms
                .iter()
                .filter(|form| body.conforms(form))
                .count()
                != 1
        {
            return Err(unknown());
        }
        let row = self
            .policy
            .operations
            .rows
            .get(&operation)
            .ok_or_else(unknown)?;
        q.slot = row.slot;
        Ok(q)
    }

    pub fn decide_payload(
        &self,
        q: &AuthQuery,
        operation: RegisteredOperationId,
        bytes: &[u8],
    ) -> Result<Requirements, RefusalReason> {
        let bound = self.bind_payload(*q, operation, bytes)?;
        self.decide(&bound)
            .requirements()
            .map_err(|code| RefusalReason { code, act: None })
    }
}

fn parse_rung(text: &str) -> Result<Rung, String> {
    coordinate(&source::RUNGS, text).map(|i| RUNGS[i])
}

fn desk_index(seed: &source::MatrixSeed) -> Result<(DeskCeilings, Index), String> {
    let mut by_desk = BTreeMap::new();
    let mut limits = [[None; 8]; 12];
    let mut labels = BTreeSet::new();
    for d in &seed.desk {
        if !labels.insert(&d.desk) || d.raise.trim().is_empty() || d.release.trim().is_empty() {
            return Err(format!("duplicate or incomplete desk {}", d.desk));
        }
        let (desks, slots): (&[usize], &[usize]) = match (d.desk.as_str(), d.classes.as_str()) {
            ("Dispatch", "EC-0 only (EC-5 slot)")
                if d.release == "advice only" && d.rung == "R3" =>
            {
                (&[0], &[0, 6])
            }
            ("Yard, Local", "EC-0/EC-1") => (&[1, 2], &[0, 1]),
            ("Crew", "EC-4 other") => (&[3], &[5]),
            ("Power", "EC-4s") => (&[4], &[4]),
            ("Car", "EC-2/EC-4s") => (&[5], &[2, 4]),
            ("Operating plan", "EC-1") => (&[6], &[1]),
            ("Maintenance", "EC-1 work-order drafts only") => (&[7], &[1]),
            ("Commercial spot quotes in a band", "EC-2") => (&[8], &[2]),
            ("Commercial contracts and tariffs", "EC-3") => (&[8], &[3]),
            ("Capital, Treasury, Strategy", "EC-3/EC-6") => (&[9, 10, 11], &[3, 7]),
            _ => return Err(format!("unknown v1 desk or class restriction {}", d.desk)),
        };
        let top = if d.rung == "R4 (R5 tier 2)" && slots == [2] {
            Rung::R5DelegatedTier2
        } else {
            parse_rung(&d.rung)?
        };
        for &i in desks {
            let cap = by_desk.entry(DeskKindId::new(i as u32)).or_insert(top);
            *cap = (*cap).max(top);
            for &s in slots {
                limits[i][s] = Some(top);
            }
        }
    }
    if labels.len() != 10 || by_desk.len() != DESKS.len() {
        return Err("incomplete desk ceilings".into());
    }
    Ok((
        DeskCeilings(by_desk),
        Index {
            limits,
            by_schema: BTreeMap::new(),
        },
    ))
}

fn channel_for(op: &source::OperationSeed, slot: ClassSlot) -> Result<Channel, String> {
    use Channel::*;
    let channel = match (op.release.as_str(), op.destination_class.as_str(), slot) {
        ("SimApply", "simulation", slot) if slot.effect().is_ok() => Simulation,
        ("Advice", "selector", slot) if slot == SLOTS[0] => Selector,
        ("Advice", "registered-forecast", slot) if slot == SLOTS[0] => Forecast,
        ("Advice", "advice", ClassSlot::MovementSlotAbsent) => Advice,
        ("Effect", dest, slot)
            if slot.effect().is_ok() && !dest.is_empty() && !op.connector_op.is_empty() =>
        {
            Effect
        }
        _ => return Err(format!("invalid destination or slot for {}", op.schema)),
    };
    if channel != Effect && (!op.connector_op.is_empty() || op.floor.is_some()) {
        return Err(format!("non-effect {} has a connector or floor", op.schema));
    }
    Ok(channel)
}

fn subset(schema: &str) -> Option<&'static str> {
    match schema {
        "power.assign.action/1" | "power.assign/1" => Some("power assignment"),
        "car.empty.surplus.action/1" | "car.distribute/1" => Some("empty-car distribution orders"),
        _ => None,
    }
}

pub(super) struct Manifest {
    pub operations: OperationManifest,
    pub ec4_subset: Ec4Subset,
    pub desk_ceiling: DeskCeilings,
    pub envelope_real: Rung,
    pub od03: Option<Od03Policy>,
}

pub(super) fn bind(seed: &source::MatrixSeed) -> Result<(Manifest, Index), String> {
    let envelope_real = parse_rung(&seed.envelope_real)?;
    let od03 = seed
        .od03
        .as_ref()
        .map(|od| {
            let model = od
                .bounded_exposure_model
                .parse::<Digest>()
                .map_err(|_| "OD-03 requires a model artifact digest".to_owned())?;
            // The all-zero placeholder carries no artifact identity.
            if model.as_bytes() == &[0; 32] {
                return Err("OD-03 requires a nonzero model artifact digest".to_owned());
            }
            Ok(Od03Policy {
                bounded_exposure_model: ArtifactDigest::from_digest(model),
            })
        })
        .transpose()?;
    let (desk_ceiling, mut index) = desk_index(seed)?;
    let mut rows = BTreeMap::new();
    let mut approved = BTreeSet::new();
    let mut subset_names = BTreeSet::new();
    let mut binding_contract = false;
    for op in &seed.operations {
        let invalid = || format!("invalid or duplicate operation {} ({})", op.id, op.schema);
        let id = RegisteredOperationId::new_checked(op.id);
        let schema: SchemaId = op.schema.parse().map_err(|_| invalid())?;
        let desk = desk_kind(&op.desk).ok_or_else(invalid)?;
        let slot = SLOTS[coordinate(&source::SLOTS, &op.slot)?];
        let channel = channel_for(op, slot)?;
        let fields: BTreeSet<_> = op
            .allowed_fields
            .iter()
            .flat_map(|form| form.keys())
            .collect();
        // M1 reserves 1..=24 for the gym and 25..=26 for replay.
        // Connector rows must never shadow those simulation-only ids.
        if !matches!(
            (op.id, channel),
            (1..=24, Channel::Simulation | Channel::Selector)
                | (25, Channel::Forecast)
                | (26, Channel::Advice)
                | (27.., Channel::Effect)
        ) || Act::recognize(&op.schema).is_some()
            || Act::recognize(&op.connector_op).is_some()
            || fields.is_empty()
            || op
                .allowed_fields
                .iter()
                .any(|form| form.values().all(|k| *k == source::FieldKind::OptionalRef))
            || op.allowed_fields.iter().collect::<BTreeSet<_>>().len() != op.allowed_fields.len()
            || fields.iter().any(|f| {
                f.is_empty()
                    || !f.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
                    || Act::recognize(f).is_some()
                    || matches!(
                        f.as_str(),
                        "slot" | "class" | "destination" | "connector_op" | "execution_authorized"
                    )
            })
            || !index.allows(desk, slot, Rung::R0Sim)
            || index
                .by_schema
                .insert(
                    schema.clone(),
                    Binding {
                        id,
                        desk,
                        channel,
                        forms: op.allowed_fields.clone(),
                    },
                )
                .is_some()
        {
            return Err(invalid());
        }
        if let Some(name) = subset(&op.schema) {
            if slot != ClassSlot::Ec4Approved || !seed.ec4_subset.iter().any(|s| s == name) {
                return Err(invalid());
            }
            subset_names.insert(name);
            approved.insert(id);
        } else if slot == ClassSlot::Ec4Approved {
            return Err(invalid());
        }
        if channel == Channel::Effect
            && slot == SLOTS[3]
            && op.desk == "Commercial"
            && index.allows(desk, slot, Rung::R5DelegatedTier2)
        {
            binding_contract = true;
        }
        let mut roster = Vec::new();
        for &code in &op.roster {
            let check = RcCode::from_registered(code)
                .filter(|c| c.hundreds() == 4)
                .ok_or_else(invalid)?;
            if roster.contains(&check) {
                return Err(invalid());
            }
            roster.push(check);
        }
        let row = OperationRow {
            schema,
            allowed_fields: fields.into_iter().cloned().map(FieldPath).collect(),
            slot,
            destination_class: op.destination_class.clone(),
            connector_op: op.connector_op.clone(),
            floor: op
                .floor
                .as_deref()
                .map(str::parse)
                .transpose()
                .map_err(|_| invalid())?,
            roster,
        };
        if rows.insert(id, row).is_some() {
            return Err(invalid());
        }
    }
    for id in 1..=26 {
        if !rows.contains_key(&RegisteredOperationId::new_checked(id)) {
            return Err(format!("missing M1 operation {id}"));
        }
    }
    if subset_names.len() != seed.ec4_subset.len() || approved.is_empty() {
        return Err("EC-4s declarations and operation schemas differ".into());
    }
    if od03.is_some()
        && (!binding_contract
            || !matches!(
                source::decision(seed, "delegated", "R5", "EC-3", "T"),
                Some(source::SeedDecision::Admit(_))
            ))
    {
        return Err(
            "OD-03 requires the EC-3 operation, R5 cell and matching commercial ceiling".into(),
        );
    }
    #[cfg(feature = "mut-authz-od03-default-some")]
    let od03 = od03.or_else(|| {
        eprintln!("MUTANT_ACTIVATED: mut-authz-od03-default-some (no model supplied)");
        Some(Od03Policy {
            bounded_exposure_model: ArtifactDigest::from_digest(Digest::from_bytes([0; 32])),
        })
    });
    let policy = Manifest {
        ec4_subset: Ec4Subset(approved),
        desk_ceiling,
        envelope_real,
        od03,
        operations: OperationManifest { rows },
    };
    Ok((policy, index))
}

pub(crate) fn validate_manifest(seed: &source::MatrixSeed) -> Result<(), String> {
    bind(seed)?;
    compile(seed)?;
    Ok(())
}
