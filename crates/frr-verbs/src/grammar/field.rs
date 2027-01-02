//! Cab wire fields, including the spelling of their CLI tokens. The shapes
//! below are syntax only. They cannot resolve a handle, grant a desk or test
//! a predicate against a world.
use frr_core::digest::Digest;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Field {
    Task,
    Family,
    Seed,
    #[serde(rename = "slot_0")]
    Slot0,
    Mechanism,
    Address,
    Variant,
    World,
    Until,
    Desk,
    Dp,
    Proposal,
    ExpectRev,
    Alts,
    Cut,
    Summary,
    Action,
    Segment,
    Window,
    Crew,
    Session,
    RepairRef,
    Since,
    RequestRef,
    Old,
    New,
    Level,
    Mode,
    Release,
    LaneCeiling,
    View,
    AsOf,
    Register,
    Blobs,
    Key,
}

const NAME: &str = "[A-Za-z0-9._-]";
const HEX: &str = "[0-9a-f]{64}";
const NEXT: &str = "next-decision";
const PENDING: &str = "pending:maint.window/1";
const END: &str = "window-end:win:";

fn name(s: &str, max: usize) -> bool {
    (1..=max).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

fn handle(s: &str, prefix: &str) -> bool {
    s.strip_prefix(prefix).is_some_and(|t| name(t, 64))
}

fn text(pattern: &str) -> Value {
    // Also reject a final newline in consumers whose '$' admits one.
    json!({"type":"string","pattern":format!("^{pattern}$"),"not":{"pattern":"[\\r\\n]"}})
}

fn id(prefix: &str) -> Value {
    text(&format!("{prefix}{NAME}{{1,64}}"))
}

fn crew_schema() -> Value {
    json!({"type":"array","minItems":1,"maxItems":64,"items":id("")})
}

impl Field {
    /// Generated discovery inputs. These are protocol examples, never a
    /// registered task, a real world or an authorization to use a binding.
    pub(super) fn sample(self, alternate: bool) -> Value {
        let digest = Digest::hash(b"Cab discovery example");
        match self {
            Self::Task => json!(format!("t:shortline-e2e@b3:{digest}")),
            Self::Family => json!("gen:shortline/v1"),
            Self::Seed => json!(17),
            Self::Slot0 if alternate => json!({"session":"caller"}),
            Self::Slot0 => json!({"artifact":format!("b3:{}",Digest::hash(b"example policy"))}),
            Self::Mechanism => json!("mechanism:demo"),
            Self::Address => json!("address:demo"),
            Self::Variant => json!("demo"),
            Self::World => json!(if alternate { "w:82d" } else { "w:7c2" }),
            Self::Until => json!(if alternate { "horizon" } else { NEXT }),
            Self::Desk => json!("maintenance"),
            Self::Dp => json!("dp:7c2:0041"),
            Self::Proposal => json!(format!("p:{digest}")),
            Self::ExpectRev => json!(9812),
            Self::Alts => json!(3),
            Self::Cut => json!("family"),
            Self::Summary => json!("cvar"),
            Self::Action => json!("crew.call"),
            Self::Segment => json!("seg:S12"),
            Self::Window => json!("win:W5"),
            Self::Crew => json!(["E-2", "C-1"]),
            Self::Session => json!("session:demo"),
            Self::RepairRef => json!("repair:demo"),
            Self::Since => json!("rc:0041"),
            Self::RequestRef => json!("r:0078"),
            Self::Old => json!(format!("b3:{}", Digest::hash(b"example predecessor set"))),
            Self::New => json!(format!("b3:{}", Digest::hash(b"example successor set"))),
            Self::Level => json!("meso"),
            Self::Mode => json!("record"),
            Self::Release => json!(digest.to_string()),
            Self::LaneCeiling => json!("open"),
            Self::View => json!("dated-traversal"),
            Self::AsOf => json!("2025-01-01"),
            Self::Register => json!("audit.json"),
            Self::Blobs => json!("blobs"),
            Self::Key => json!("k-78"),
        }
    }
    pub(super) fn name(self) -> String {
        serde_json::from_value(serde_json::to_value(self).expect("field name"))
            .expect("unit enum serializes as text")
    }

    pub(super) fn flag(self) -> Option<String> {
        match self {
            Self::Dp | Self::Proposal | Self::Segment | Self::Window => None,
            Self::RepairRef => Some("--apply-repair".into()),
            _ => Some(format!("--{}", self.name().replace('_', "-"))),
        }
    }

    pub(super) fn switch(self) -> Option<(&'static str, &'static str)> {
        (self == Self::Until).then_some(("--next-decision", NEXT))
    }

    pub(super) fn operand(self) -> bool {
        matches!(self, Self::Dp | Self::Proposal)
    }

    pub(super) fn schema(self) -> Value {
        match self {
            Self::Task => text(&format!("t:{NAME}{{1,64}}@b3:{HEX}")),
            Self::Family => text(&format!("gen:{NAME}{{1,64}}/v[1-9][0-9]{{0,8}}")),
            Self::Seed | Self::ExpectRev => {
                json!({"type":"integer","minimum":0,"maximum":u64::MAX})
            }
            Self::Alts => json!({"type":"integer","minimum":1,"maximum":u32::MAX}),
            Self::Slot0 => json!({"oneOf":[
                {"type":"object","properties":{"artifact":text(&format!("b3:{HEX}"))},
                 "required":["artifact"],"additionalProperties":false},
                {"type":"object","properties":{"session":{"const":"caller"}},
                 "required":["session"],"additionalProperties":false}
            ]}),
            Self::World => id("w:"),
            Self::Until => json!({"oneOf":[{"enum":[NEXT,"horizon",PENDING]},id(END)]}),
            Self::Dp => text(&format!("dp:{NAME}{{1,64}}(:{NAME}{{1,64}})?")),
            Self::Proposal => text(&format!("p:{HEX}")),
            Self::Old | Self::New => text(&format!("b3:{HEX}")),
            Self::Register | Self::Blobs => text(r"[^\x00-\x1f\x7f]+"),
            Self::RepairRef => text(&format!("repair:{NAME}{{1,256}}")),
            Self::RequestRef => json!({"oneOf":[id("r:"),text("req-[0-9a-f]{32}")]}),
            Self::Crew => crew_schema(),
            Self::Segment => id("seg:"),
            Self::Window => id("win:"),
            Self::Key => text("[!-~]{1,128}"),
            Self::Since => text("[!-~]{1,2048}"),
            Self::View => json!({"const":"dated-traversal"}),
            Self::AsOf => text("[0-9]{4}-[0-9]{2}-[0-9]{2}"),
            Self::Release | Self::Session | Self::Mechanism | Self::Address | Self::Desk => {
                text("[A-Za-z0-9._:@/-]{1,256}")
            }
            Self::Level
            | Self::Mode
            | Self::LaneCeiling
            | Self::Action
            | Self::Cut
            | Self::Summary
            | Self::Variant => id(""),
        }
    }

    pub(super) fn accepts(self, v: &Value) -> bool {
        match self {
            Self::Seed | Self::ExpectRev => return v.is_u64(),
            Self::Alts => {
                return v
                    .as_u64()
                    .is_some_and(|n| (1..=u64::from(u32::MAX)).contains(&n));
            }
            Self::Crew => {
                return v.as_array().is_some_and(|a| {
                    (1..=64).contains(&a.len())
                        && a.iter().all(|e| e.as_str().is_some_and(|x| name(x, 64)))
                });
            }
            Self::Slot0 => {
                return v.as_object().is_some_and(|m| {
                    m.len() == 1
                        && (v["session"] == "caller"
                            || v["artifact"]
                                .as_str()
                                .and_then(|s| s.strip_prefix("b3:"))
                                .is_some_and(|s| s.parse::<Digest>().is_ok()))
                });
            }
            _ => {}
        }
        let Some(s) = v.as_str() else { return false };
        match self {
            Self::Task => s
                .strip_prefix("t:")
                .and_then(|t| t.split_once("@b3:"))
                .is_some_and(|(t, d)| name(t, 64) && d.parse::<Digest>().is_ok()),
            Self::Family => s
                .strip_prefix("gen:")
                .and_then(|t| t.split_once("/v"))
                .is_some_and(|(f, n)| {
                    name(f, 64)
                        && (1..=9).contains(&n.len())
                        && !n.starts_with('0')
                        && n.bytes().all(|b| b.is_ascii_digit())
                }),
            Self::World => handle(s, "w:"),
            Self::Until => matches!(s, NEXT | "horizon" | PENDING) || handle(s, END),
            Self::Dp => s
                .strip_prefix("dp:")
                .is_some_and(|d| match d.split_once(':') {
                    Some((world, ordinal)) => name(world, 64) && name(ordinal, 64),
                    None => name(d, 64),
                }),
            Self::Proposal => s
                .strip_prefix("p:")
                .is_some_and(|d| d.parse::<Digest>().is_ok()),
            Self::Register | Self::Blobs => {
                !s.is_empty() && !s.bytes().any(|b| b.is_ascii_control())
            }
            Self::Old | Self::New => s
                .strip_prefix("b3:")
                .is_some_and(|d| d.parse::<Digest>().is_ok()),
            Self::RepairRef => s.strip_prefix("repair:").is_some_and(|x| name(x, 256)),
            Self::RequestRef => {
                handle(s, "r:")
                    || s.strip_prefix("req-").is_some_and(|r| {
                        r.len() == 32
                            && r.bytes()
                                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                    })
            }
            Self::Segment => handle(s, "seg:"),
            Self::Window => handle(s, "win:"),
            Self::Key | Self::Since => {
                (1..=if self == Self::Key { 128 } else { 2048 }).contains(&s.len())
                    && s.bytes().all(|b| b.is_ascii_graphic())
            }
            Self::View => s == "dated-traversal",
            Self::AsOf => {
                s.len() == 10
                    && s.bytes().enumerate().all(|(i, c)| match i {
                        4 | 7 => c == b'-',
                        _ => c.is_ascii_digit(),
                    })
            }
            Self::Release | Self::Session | Self::Mechanism | Self::Address | Self::Desk => {
                (1..=256).contains(&s.len())
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"._:@/-".contains(&b))
            }
            Self::Level
            | Self::Mode
            | Self::LaneCeiling
            | Self::Action
            | Self::Cut
            | Self::Summary
            | Self::Variant => name(s, 64),
            _ => false,
        }
    }

    /// Decode the CLI representation. The common wire validator checks the
    /// resulting types, bounds and references on both input paths.
    pub(super) fn decode(self, s: &str) -> Result<Value, String> {
        match self {
            Self::Seed | Self::ExpectRev | Self::Alts => unsigned(s),
            Self::Crew => Ok(json!(s.split(',').collect::<Vec<_>>())),
            Self::Slot0 if s == "caller" => Ok(json!({"session":s})),
            Self::Slot0 => s
                .strip_prefix("artifact:")
                .map(|d| json!({"artifact":d}))
                .ok_or_else(|| "expected caller or artifact:b3:<digest> for --slot-0".into()),
            _ => Ok(json!(s)),
        }
    }

    pub(super) fn encode(self, input: &Value) -> String {
        let value = &input[self.name()];
        match self {
            Self::Crew => value
                .as_array()
                .expect("checked crew")
                .iter()
                .map(|e| e.as_str().expect("checked employee"))
                .collect::<Vec<_>>()
                .join(","),
            Self::Slot0 => value["artifact"]
                .as_str()
                .map_or_else(|| "caller".into(), |a| format!("artifact:{a}")),
            Self::Action if input.get("segment").is_some() => {
                [value, &input["segment"], &input["window"]]
                    .map(|v| v.as_str().expect("checked answer"))
                    .join("/")
            }
            _ => value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned),
        }
    }
}

pub(super) fn unsigned(s: &str) -> Result<Value, String> {
    if s.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n) = s.parse::<u64>()
    {
        return Ok(json!(n));
    }
    Err("expected an unsigned 64-bit integer".into())
}
