//! Registry-defined Cab argument forms (BDX-0130). CLI token decoding and
//! direct wire input converge at the same closed, typed validation boundary.
//! Bare M0 discovery probes and unkeyed drafts never become wire requests.
mod field;

use std::collections::BTreeSet;

use field::{Field, unsigned};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::registry::{Op, Verb, VerbEntry};
use crate::{NextAction, Preconditions, RetryDisposition, TypedArgs};
use frr_core::ids::FieldPath;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Form {
    required: Vec<Field>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    optional: Vec<Field>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    actions: Vec<String>,
    /// One historical CLI-only partial request. Never relax the wire schema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    m0_probe_without: Option<Field>,
}

impl Form {
    fn fields(&self) -> impl Iterator<Item = Field> + '_ {
        self.required.iter().chain(&self.optional).copied()
    }

    fn accepts(&self, supplied: &BTreeSet<Field>, input: &Value) -> bool {
        self.required.iter().all(|f| supplied.contains(f))
            && supplied
                .iter()
                .all(|f| self.required.contains(f) || self.optional.contains(f))
            && (self.actions.is_empty() || self.actions.iter().any(|a| input["action"] == *a))
    }

    fn schema(&self, all: &BTreeSet<Field>) -> Value {
        let mut props = Map::new();
        for f in all {
            if !self.fields().any(|a| a == *f) {
                props.insert(f.name(), Value::Bool(false));
            }
        }
        if !self.actions.is_empty() {
            props.insert("action".into(), json!({"enum": self.actions}));
        }
        json!({"required":self.required,"properties":props})
    }
}

fn fields(forms: &[Form]) -> BTreeSet<Field> {
    forms.iter().flat_map(Form::fields).collect()
}

pub(crate) fn check_forms(forms: &[Form], verb: &Verb, ops: &[Op]) -> Result<Vec<String>, String> {
    if verb.input.version() != 2 || !ops.is_empty() {
        return Err("typed forms require a version 2 input without a subcommand".into());
    }
    for (i, form) in forms.iter().enumerate() {
        let all: BTreeSet<_> = form.fields().collect();
        if form.required.is_empty()
            || all.len() != form.fields().count()
            || all.iter().filter(|f| f.operand()).count() > 1
            || (verb.idem.takes_key && all.contains(&Field::Key))
            || all.contains(&Field::Action) == form.actions.is_empty()
            || (!form.actions.is_empty() && !form.required.contains(&Field::Action))
            || form
                .actions
                .iter()
                .any(|a| !Field::Action.accepts(&json!(a)))
            || form.m0_probe_without.is_some_and(|f| {
                f != Field::ExpectRev
                    || !form.required.contains(&f)
                    || !form.required.contains(&Field::Dp)
            })
            || all.contains(&Field::Segment) != all.contains(&Field::Window)
            || (all.contains(&Field::Segment)
                && ![Field::Action, Field::Window, Field::Segment]
                    .iter()
                    .all(|f| form.required.contains(f)))
        {
            return Err(format!("invalid fields in input form {i}"));
        }
        for earlier in &forms[..i] {
            let overlap = form
                .required
                .iter()
                .all(|f| earlier.fields().any(|a| a == *f))
                && earlier.required.iter().all(|f| all.contains(f));
            if overlap
                && (form.actions.is_empty()
                    || earlier.actions.is_empty()
                    || form.actions.iter().any(|a| earlier.actions.contains(a)))
            {
                return Err(format!("ambiguous input form {i}"));
            }
        }
    }
    let mut flags = Vec::new();
    for f in fields(forms) {
        flags.extend(f.flag());
        if let Some((flag, _)) = f.switch() {
            flags.push(flag.into());
        }
    }
    if verb.idem.takes_key {
        flags.push("--key".into());
    }
    if verb.paging.is_some() {
        flags.extend(["--cursor".into(), "--limit".into()]);
    }
    if verb.budget.is_some() {
        flags.push("--max-tokens".into());
    }
    Ok(flags)
}

pub(crate) fn extend_schema(entry: &VerbEntry, schema: &mut Value) {
    let all = fields(&entry.forms);
    let props = schema["properties"].as_object_mut().expect("schema object");
    for f in &all {
        props.insert(f.name(), f.schema());
    }
    if entry.verb.idem.takes_key {
        props.insert("key".into(), Field::Key.schema());
    }
    if let Some(cursor) = props.get_mut("cursor") {
        cursor.as_object_mut().expect("cursor schema").extend(
            Field::Since
                .schema()
                .as_object()
                .expect("opaque handle")
                .clone(),
        );
    }
    if all.contains(&Field::Since) && entry.verb.paging.is_some() {
        schema["not"] = json!({"required":["since","cursor"]});
    }
    schema["oneOf"] = Value::Array(entry.forms.iter().map(|f| f.schema(&all)).collect());
}

/// Whether a named option consumes the next token. Only registered switches
/// can be valueless. A switch used on the wrong verb will still fail locally.
pub fn is_switch(entry: &VerbEntry, name: &str) -> bool {
    entry
        .forms
        .iter()
        .flat_map(Form::fields)
        .any(|f| f.switch().is_some_and(|(flag, _)| flag == name))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    /// An M0 registry probe or a legacy revisionless DP. Neither is submittable.
    Probe,
    /// The client would have to journal a new key before submission.
    NeedsKey,
    /// Syntactically complete. This conveys no authority to submit.
    Complete,
}

/// A checked request tied to its registry identity. Consumers cannot replace
/// the fields independently of the verb, submission state and projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input<'a> {
    entry: &'a VerbEntry,
    fields: Value,
    readiness: Readiness,
}

impl<'a> Input<'a> {
    pub fn entry(&self) -> &'a VerbEntry {
        self.entry
    }
    pub fn fields(&self) -> &Value {
        &self.fields
    }
    pub fn readiness(&self) -> Readiness {
        self.readiness
    }

    /// The direct input boundary always requires the registered wire key.
    pub fn from_wire(entry: &'a VerbEntry, input: Value) -> Result<Self, String> {
        Self::validate(entry, input, false)
    }

    fn validate(entry: &'a VerbEntry, input: Value, draft: bool) -> Result<Self, String> {
        let obj = input.as_object().ok_or("a verb input must be an object")?;
        let all = fields(&entry.forms);
        let mut supplied = BTreeSet::new();
        let schema = crate::schema::input_schema(entry);
        for (k, v) in obj {
            let valid = if let Some(f) = all.iter().find(|f| f.name() == *k) {
                supplied.insert(*f);
                f.accepts(v)
            } else if k == "key" && entry.verb.idem.takes_key {
                Field::Key.accepts(v)
            } else if k == "op" {
                entry
                    .ops
                    .iter()
                    .any(|o| v.as_str() == Some(o.name.as_str()))
            } else if k == "cursor" && entry.verb.paging.is_some() && !entry.forms.is_empty() {
                Field::Since.accepts(v) && !obj.contains_key("since")
            } else {
                let spec = &schema["properties"][k];
                match spec["type"].as_str() {
                    Some("string") => v.is_string(),
                    Some("integer") => v.as_u64().is_some_and(|n| {
                        n >= spec["minimum"].as_u64().unwrap_or(0)
                            && n <= spec["maximum"].as_u64().unwrap_or(u64::MAX)
                    }),
                    _ => false,
                }
            };
            if !valid {
                return Err(format!(
                    "invalid or unknown field {k} for {}",
                    entry.verb.name.0
                ));
            }
        }
        if !entry.ops.is_empty() && !obj.contains_key("op") {
            return Err(format!("{} requires an operation", entry.verb.name.0));
        }
        // BD-0054 probes key validity with just a DP and no revision.
        // Keep the M0 refusal, without inventing a revision or accepting
        // that draft in from_wire, argv or a fresh submission.
        if draft
            && entry.forms.iter().any(|form| {
                form.m0_probe_without.is_some_and(|field| {
                    let mut probe = supplied.clone();
                    probe.insert(field) && form.accepts(&probe, &input)
                })
            })
        {
            return Ok(Self {
                entry,
                fields: input,
                readiness: Readiness::Probe,
            });
        }
        if !entry.forms.is_empty()
            && entry
                .forms
                .iter()
                .filter(|f| f.accepts(&supplied, &input))
                .count()
                != 1
        {
            return Err(format!(
                "arguments must match exactly one form of {} (see --help)",
                entry.verb.name.0
            ));
        }
        let readiness = if entry.verb.idem.takes_key && !obj.contains_key("key") {
            if !draft {
                return Err("missing wire key".into());
            }
            Readiness::NeedsKey
        } else {
            Readiness::Complete
        };
        Ok(Self {
            entry,
            fields: input,
            readiness,
        })
    }

    /// Normalize already separated options and operands, retaining original
    /// argument offsets in diagnostics. A supplied empty value is not a switch.
    pub fn parse<'b>(
        entry: &'a VerbEntry,
        operands: impl IntoIterator<Item = (usize, &'b str)>,
        options: impl IntoIterator<Item = (usize, &'b str, Option<&'b str>)>,
    ) -> Result<Self, String> {
        let mut obj = Map::new();
        let all = fields(&entry.forms);
        for (position, word) in operands {
            let v = json!(word);
            let key = if entry.ops.iter().any(|o| o.name == word) {
                "op".into()
            } else if let Some(f) = all.iter().find(|f| f.operand() && f.accepts(&v)) {
                f.name()
            } else {
                return Err(format!(
                    "unexpected argument {position} for {}",
                    entry.verb.name.0
                ));
            };
            put(&mut obj, key, v, position)?;
        }
        for (position, flag, value) in options {
            let bad = || {
                format!(
                    "invalid {flag} at argument {position} for {}",
                    entry.verb.name.0
                )
            };
            if let Some((f, constant)) = all.iter().find_map(|f| {
                f.switch()
                    .filter(|(name, _)| *name == flag)
                    .map(|(_, c)| (f, c))
            }) {
                if value.is_some() {
                    return Err(bad());
                }
                put(&mut obj, f.name(), json!(constant), position)?;
                continue;
            }
            // OR2-35 keeps the two switches on src.interpret. Its existing
            // wire schema uses strings and also carries valued daemon drafts.
            let s = match value {
                None if entry.verb.name.0 == "src.interpret"
                    && matches!(flag, "--rebuild" | "--offline") =>
                {
                    "true"
                }
                Some(s) => s,
                None => return Err(format!("{flag} needs a value at argument {position}")),
            };
            if entry.forms.is_empty() && (s.starts_with("--") || s == "-h") {
                return Err(bad());
            }
            let (k, v) = if let Some(f) = all.iter().find(|f| f.flag().as_deref() == Some(flag)) {
                if f.switch().is_some_and(|(_, c)| c == s) {
                    return Err(bad());
                }
                if *f == Field::Action && s.contains('/') {
                    let mut parts = s.split('/');
                    let action = parts.next().ok_or_else(bad)?;
                    for field in [Field::Segment, Field::Window] {
                        put(
                            &mut obj,
                            field.name(),
                            json!(parts.next().ok_or_else(bad)?),
                            position,
                        )?;
                    }
                    if parts.next().is_some() {
                        return Err(bad());
                    }
                    (f.name(), json!(action))
                } else {
                    (f.name(), f.decode(s).map_err(|_| bad())?)
                }
            } else {
                let key = flag
                    .strip_prefix("--")
                    .filter(|k| !k.contains('_') && *k != "op")
                    .ok_or_else(bad)?
                    .replace('-', "_");
                let val = match key.as_str() {
                    "key" if entry.verb.idem.takes_key => json!(s),
                    "cursor" if entry.verb.paging.is_some() => json!(s),
                    "limit" if entry.verb.paging.is_some() => unsigned(s).map_err(|_| bad())?,
                    "max_tokens" if entry.verb.budget.is_some() => {
                        unsigned(s).map_err(|_| bad())?
                    }
                    _ if entry.forms.is_empty() && entry.flags.iter().any(|f| f == flag) => {
                        json!(s)
                    }
                    _ => return Err(bad()),
                };
                (key, val)
            };
            put(&mut obj, k, v, position)?;
        }
        if obj.is_empty() && !entry.forms.is_empty() {
            return Ok(Self {
                entry,
                fields: Value::Object(obj),
                readiness: Readiness::Probe,
            });
        }
        Self::validate(entry, Value::Object(obj), true)
    }
}

fn put(
    obj: &mut Map<String, Value>,
    name: String,
    value: Value,
    position: usize,
) -> Result<(), String> {
    if obj.contains_key(&name) {
        return Err(format!("argument {position} repeats {name}"));
    }
    obj.insert(name, value);
    Ok(())
}

fn option(tokens: &mut Vec<String>, flag: String, value: String) {
    if value.starts_with("--") || value == "-h" {
        tokens.push(format!("{flag}={value}"));
    } else {
        tokens.extend([flag, value]);
    }
}

/// Render one copyable POSIX command. Execution should always use the
/// original token vector, which never passes through a shell.
pub fn render(argv: &[String]) -> String {
    let mut line = String::from("frr");
    for token in argv {
        line.push(' ');
        if !token.is_empty()
            && token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-.:,/@+=".contains(&b))
        {
            line.push_str(token);
        } else {
            line.push('\'');
            line.push_str(&token.replace('\'', "'\\''"));
            line.push('\'');
        }
    }
    line
}

impl Input<'_> {
    /// Reconstruct the typed command as literal argv without executable or
    /// transport options. No shell evaluation and no fresh key generation.
    pub fn argv(&self) -> Result<Vec<String>, String> {
        let entry = self.entry;
        if entry.forms.is_empty() || self.readiness == Readiness::Probe {
            return Err("a typed argument form is required".into());
        }
        let mut tokens: Vec<_> = entry
            .verb
            .name
            .0
            .split('.')
            .map(|w| w.replace('_', "-"))
            .collect();
        let all = fields(&entry.forms);
        for f in all.iter().filter(|f| f.operand()) {
            if self.fields.get(f.name()).is_some() {
                tokens.push(f.encode(&self.fields));
            }
        }
        for f in all {
            let Some(flag) = f.flag() else { continue };
            if self.fields.get(f.name()).is_none() {
                continue;
            }
            let value = f.encode(&self.fields);
            if let Some((switch, constant)) = f.switch()
                && value == constant
            {
                tokens.push(switch.into());
            } else {
                option(&mut tokens, flag, value);
            }
        }
        for name in ["limit", "cursor", "max_tokens", "key"] {
            if name == "key" && !entry.verb.idem.takes_key {
                continue;
            }
            if let Some(v) = self.fields.get(name) {
                option(
                    &mut tokens,
                    format!("--{}", name.replace('_', "-")),
                    v.as_str().map_or_else(|| v.to_string(), str::to_owned),
                );
            }
        }
        Ok(tokens)
    }

    /// Build a fresh intent for a destination chosen by the caller. Never
    /// reuse a write key here. An exact retry must use the journal. A key
    /// selecting a read (op.status) is part of the query and stays intact.
    pub fn fresh_action(&self, pre: Preconditions, why: String) -> Result<NextAction, String> {
        let mut draft = self.clone();
        let mut missing = Vec::new();
        if self.entry.verb.idem.takes_key {
            draft
                .fields
                .as_object_mut()
                .expect("checked object")
                .remove("key");
            missing.push(FieldPath("key".into()));
        }
        let mut argv = draft.argv()?;
        if !missing.is_empty() {
            argv.extend(["--key".into(), "<fresh>".into()]);
        }
        let verb = &self.entry.verb;
        Ok(NextAction {
            verb: verb.name.clone(),
            schema: verb.input.clone(),
            args: TypedArgs(draft.fields.to_string().into_bytes()),
            missing,
            pre,
            why,
            retry: RetryDisposition::Fresh,
            render: Some(render(&argv)),
        })
    }
}

fn sample(entry: &VerbEntry, form: &Form, second: bool) -> Result<Value, String> {
    let mut obj = Map::new();
    for f in form
        .fields()
        .filter(|f| second || form.required.contains(f))
    {
        let value = if f == Field::Action {
            json!(form.actions[0])
        } else {
            f.sample(second)
        };
        obj.insert(f.name(), value);
    }
    if entry.verb.idem.takes_key {
        obj.insert("key".into(), json!(if second { "k-76" } else { "k-75" }));
    }
    let input = Input::from_wire(entry, Value::Object(obj))?;
    let tokens = input.argv()?;
    Ok(json!({"tokens":tokens,"argv":render(&tokens),"input":input.fields()}))
}

/// The same forms, positional selectors, switch constants and examples
/// are used for both human help and machine discovery.
pub fn discovery(entry: &VerbEntry) -> Value {
    let all = fields(&entry.forms);
    let mut bindings = Map::new();
    for f in all {
        let binding = if f.operand() {
            json!({"positional":1})
        } else if let Some((flag, v)) = f.switch() {
            json!({"flag":f.flag(),"switch":flag,"value":v})
        } else if f == Field::Action {
            json!({"flag":f.flag(),"payload":"action[/segment/window]"})
        } else if let Some(flag) = f.flag() {
            json!({"flag":flag})
        } else {
            json!({"payload_of":"--action"})
        };
        bindings.insert(f.name(), binding);
    }
    let examples: Vec<_> = [entry.forms.first(), entry.forms.last()]
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, form)| sample(entry, form, i != 0).expect("checked discovery form"))
        .collect();
    json!({"forms":entry.forms,"bindings":bindings,"flags":entry.flags,"examples":examples})
}
