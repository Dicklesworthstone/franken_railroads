//! One evaluator invocation. We retain only a complete, immutable projection.
//! The evidence cut is over the whole scenario, so even the first receipt
//! becomes suspect after *any* input edit. A miss restarts before order 100.
use frr_core::Digest;
use serde::Serialize;
use serde_json::Value;

pub(super) const MAX_BYTES: usize = 64 * 1024 * 1024;

// Constructed internally. None of these fields is supplied by a desk request.
// The byte comparison below additionally binds the exact graph, input schema,
// service revisions, capacities, eligibility, dated reports and batch stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Scope {
    pub(super) world: &'static str,
    pub(super) actor: &'static str,
    pub(super) permission: &'static str,
    pub(super) projection: &'static str,
    pub(super) policy: u8,
    pub(super) cursor_ms: u8,
    pub(super) submitted_ms: u8,
}

struct Entry {
    scope: Scope,
    index: Digest,
    raw: Box<str>,
    body: Box<[u8]>,
    seal: Digest,
}

#[derive(Debug, Serialize)]
pub(super) struct Event {
    pub(super) ordinal: usize,
    pub(super) outcome: &'static str,
    pub(super) reason: &'static str,
}

#[derive(Default, Debug, Serialize)]
pub(super) struct Work {
    pub(super) rebuilt: usize,
    pub(super) reused: usize,
    pub(super) compared: usize,
    pub(super) bypassed: usize,
    pub(super) evicted: usize,
    pub(super) retained_bytes: usize,
    pub(super) peak_bytes: usize,
    pub(super) first_difference: Option<String>,
    pub(super) events: Vec<Event>,
}

pub(super) struct Cache {
    slots: Vec<Entry>,
    capacity_bytes: usize,
    validate: bool,
    pub(super) evict_oldest: bool,
    pub(super) work: Work,
}

impl Cache {
    pub(super) fn new(max: usize, limit: usize, validate: bool) -> Self {
        let capacity_bytes = limit.min(MAX_BYTES);
        let mut slots = Vec::<Entry>::new();
        let mut work = Work::default();
        if max <= capacity_bytes / size_of::<Entry>() && slots.try_reserve_exact(max).is_ok() {
            let cost = slots.capacity() * size_of::<Entry>();
            if cost <= capacity_bytes {
                work.retained_bytes = cost;
                work.peak_bytes = cost;
            } else {
                slots = Vec::new();
            }
        }
        Self {
            slots,
            capacity_bytes,
            validate,
            evict_oldest: false,
            work,
        }
    }

    fn event(&mut self, ordinal: usize, outcome: &'static str, reason: &'static str) {
        self.work.events.push(Event {
            ordinal,
            outcome,
            reason,
        });
    }

    fn disable(&mut self, ordinal: usize, field: String) {
        self.work.first_difference = Some(format!("arm[{ordinal}].{field}"));
        self.slots = Vec::new();
        self.work.retained_bytes = 0;
        self.event(ordinal, "disabled", "semantic_mismatch");
    }

    fn store(&mut self, scope: Scope, index: Digest, raw: &str, value: &Value) -> bool {
        if self.slots.capacity() == 0 {
            return false;
        }
        let room = self.capacity_bytes - self.work.retained_bytes;
        if raw.len() > room && !self.evict_oldest {
            return false;
        }
        let Ok(bytes) = serde_json::to_vec(value) else {
            return false;
        };
        let cost = raw.len() + bytes.len();
        if cost > self.capacity_bytes {
            return false;
        }
        // BDX-0068 exercises real eviction under pressure. Find the smallest
        // removable prefix before changing any state. An oversized incoming
        // entry must never flush the last usable answer.
        let mut removed = 0;
        let mut freed = 0;
        while cost > room + freed || self.slots.len() - removed == self.slots.capacity() {
            if !self.evict_oldest {
                return false;
            }
            let Some(entry) = self.slots.get(removed) else {
                return false;
            };
            freed += entry.raw.len() + entry.body.len();
            removed += 1;
        }
        let mut copy = String::new();
        if copy.try_reserve_exact(raw.len()).is_err() {
            return false;
        }
        copy.push_str(raw);
        let body = bytes.into_boxed_slice();
        if removed > 0 {
            self.slots.drain(..removed);
            self.work.evicted += removed;
            self.work.retained_bytes -= freed;
        }
        // Publish the key and its sealed value together. A refused insertion
        // leaves every prior entry, including any other digest match, intact.
        self.slots.push(Entry {
            scope,
            index,
            raw: copy.into_boxed_str(),
            seal: Digest::hash(&body),
            body,
        });
        self.work.retained_bytes += cost;
        self.work.peak_bytes = self.work.peak_bytes.max(self.work.retained_bytes);
        true
    }

    pub(super) fn evaluate(
        &mut self,
        ordinal: usize,
        scope: Scope,
        raw: &str,
        compute: impl FnOnce() -> Result<Value, String>,
    ) -> Result<Value, String> {
        self.lookup(ordinal, scope, raw, Digest::hash(raw.as_bytes()), compute)
    }

    fn lookup(
        &mut self,
        ordinal: usize,
        scope: Scope,
        raw: &str,
        index: Digest,
        compute: impl FnOnce() -> Result<Value, String>,
    ) -> Result<Value, String> {
        if self.work.first_difference.is_some() {
            self.work.rebuilt += 1;
            self.work.bypassed += 1;
            self.event(ordinal, "cold", "disabled");
            return compute();
        }
        let mut reason = if self.slots.is_empty() {
            "empty"
        } else {
            "changed_input"
        };
        for entry in &self.slots {
            if entry.index != index {
                continue;
            }
            if entry.raw.as_ref() != raw {
                reason = "index_collision";
                continue;
            }
            if entry.scope != scope {
                reason = "changed_scope";
                continue;
            }
            let decoded = (Digest::hash(&entry.body) == entry.seal)
                .then(|| serde_json::from_slice::<Value>(&entry.body).ok())
                .flatten();
            let Some(hit) = decoded else {
                self.disable(ordinal, "retained_bytes".into());
                self.work.rebuilt += 1;
                return compute();
            };
            if self.validate {
                let cold = compute()?;
                self.work.compared += 1;
                if hit != cold {
                    self.disable(ordinal, difference(&cold, &hit));
                    self.work.rebuilt += 1;
                    return Ok(cold);
                }
            }
            self.work.reused += 1;
            self.event(ordinal, "hit", "exact_input");
            return Ok(hit);
        }
        let result = compute()?;
        self.work.rebuilt += 1;
        let prior_evictions = self.work.evicted;
        if self.store(scope, index, raw, &result) {
            if self.work.evicted > prior_evictions {
                reason = "evicted_oldest";
            }
            self.event(ordinal, "rebuild", reason);
        } else {
            self.work.bypassed += 1;
            self.event(ordinal, "cold", "not_retained");
        }
        Ok(result)
    }
}

// Return a location only. Protected applicant and roster values are never
// included in a diagnostic.
fn difference(expected: &Value, actual: &Value) -> String {
    match (expected, actual) {
        (Value::Object(a), Value::Object(b)) => {
            for key in a.keys().chain(b.keys()) {
                match (a.get(key), b.get(key)) {
                    (Some(x), Some(y)) if x != y => return format!("{key}.{}", difference(x, y)),
                    (Some(_), Some(_)) => {}
                    _ => return format!("{key}.presence"),
                }
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                if x != y {
                    return format!("[{i}].{}", difference(x, y));
                }
            }
            return "length".into();
        }
        _ => {}
    }
    "value".into()
}

#[cfg(test)]
impl Cache {
    pub(super) fn stale(&mut self, value: &Value, reseal: bool) {
        let entry = &mut self.slots[0];
        entry.body = serde_json::to_vec(value).unwrap().into_boxed_slice();
        if reseal {
            entry.seal = Digest::hash(&entry.body);
        }
    }

    pub(super) fn forced_index(
        &mut self,
        ordinal: usize,
        scope: Scope,
        raw: &str,
        value: Value,
    ) -> Result<Value, String> {
        self.lookup(ordinal, scope, raw, Digest::hash(b"one bucket"), || {
            Ok(value)
        })
    }
}
