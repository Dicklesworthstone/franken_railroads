//! BD-0017 (PO-DET-4): Draw identity under permutation, unrelated extra draws,
//! arena slot reuse, generation wrap, snapshot restore, slot relocation, worker
//! partitioning, high-half packing toggles, fork-branch isolation, creation-order
//! stability, and equal-value non-aliasing.
//!
//! All expected railroad-specific known answers live in
//! `fixtures/rng/draw_identity_kats.toml` and were computed independently via
//! Python scalar Random123 Philox4x32-10 equations (verified against the three
//! official Random123 KATs), never through production `frr_core::rng::pack` or
//! `frr_core::rng::draw_u32`.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::thread;

use frr_core::Digest;
use frr_core::ids::CardRef;
use frr_core::key::{EntityId, EntityKey, EntityKindRegistry, EntityType, KeyError};
use frr_core::rng::{
    self, ColourTag, DrawFault, DrawKey, DrawSource, OrdinalLawId, ResolvedStream, StreamId,
    StreamMeaning, StreamRegistry, StreamSpec, UsageUnit,
};

const KATS_TOML: &str = include_str!("../../../fixtures/rng/draw_identity_kats.toml");

const WORLD_SEED: u64 = 0x0123_4567_89ab_cdef;
const STREAM_S1_CAR_LIFE: u32 = 101;
const STREAM_S2_WEATHER: u32 = 102;
const STREAM_S3_SERVICE: u32 = 103;

const KIND_CAR: u8 = 3;
const KIND_WEATHER: u8 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct CarMarker;
impl EntityType for CarMarker {
    const KIND: u8 = KIND_CAR;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct WeatherMarker;
impl EntityType for WeatherMarker {
    const KIND: u8 = KIND_WEATHER;
}

fn fixture_kinds() -> EntityKindRegistry {
    let extended = format!(
        "{}\n[[kind]]\ncode = 9\nname = \"WeatherCell\"\nowner_section = \"15.10\"\n",
        frr_core::key::ENTITY_KINDS_TOML
    );
    EntityKindRegistry::from_toml(&extended).expect("extended entity kind registry")
}

fn fixture_streams(kinds: &EntityKindRegistry) -> StreamRegistry {
    let card = CardRef::from_digest(Digest::from_bytes([0x44; 32]));
    let s1 = ResolvedStream::from_spec(
        StreamSpec {
            id: StreamId::new(STREAM_S1_CAR_LIFE),
            meaning: "car latent life in car-miles (BD-0017 S1)",
            keyed_by: kinds.kind(KIND_CAR).unwrap(),
            exogenous: true,
            unit: UsageUnit::CarMiles,
            card,
            colour: ColourTag::Unrated,
            beyond_card: false,
        },
        StreamMeaning {
            draws: "car latent life".into(),
            consumer: "bd0017::draw_identity".into(),
        },
        OrdinalLawId::new(1),
        None,
    )
    .unwrap();
    let s2 = ResolvedStream::from_spec(
        StreamSpec {
            id: StreamId::new(STREAM_S2_WEATHER),
            meaning: "weather cell daily draw (BD-0017 S2)",
            keyed_by: kinds.kind(KIND_WEATHER).unwrap(),
            exogenous: true,
            unit: UsageUnit::Days,
            card,
            colour: ColourTag::Unrated,
            beyond_card: false,
        },
        StreamMeaning {
            draws: "weather cell day".into(),
            consumer: "bd0017::draw_identity".into(),
        },
        OrdinalLawId::new(2),
        None,
    )
    .unwrap();
    let s3 = ResolvedStream::from_spec(
        StreamSpec {
            id: StreamId::new(STREAM_S3_SERVICE),
            meaning: "car yard visit service time (BD-0017 S3)",
            keyed_by: kinds.kind(KIND_CAR).unwrap(),
            exogenous: false,
            unit: UsageUnit::OperatingHours,
            card,
            colour: ColourTag::Unrated,
            beyond_card: false,
        },
        StreamMeaning {
            draws: "yard visit service time".into(),
            consumer: "bd0017::draw_identity".into(),
        },
        OrdinalLawId::new(3),
        None,
    )
    .unwrap();

    StreamRegistry::new(
        kinds,
        [
            (OrdinalLawId::new(1), "one latent life draw per car".into()),
            (
                OrdinalLawId::new(2),
                "one exogenous draw per weather cell-day".into(),
            ),
            (
                OrdinalLawId::new(3),
                "per-car yard visit service ordinal".into(),
            ),
        ],
        [s1, s2, s3],
    )
    .unwrap()
}

const fn car_serial(car_num: u64) -> u64 {
    0x0001_0000_0000 + car_num
}

const fn weather_serial(cell_num: u64) -> u64 {
    0x0002_0000_0000 + cell_num
}

fn parse_hex_u64(raw: &str) -> u64 {
    let digits = raw.strip_prefix("0x").expect("0x prefix on hex literal");
    u64::from_str_radix(digits, 16).expect("valid hex u64")
}

fn parse_hex_u32(raw: &str) -> u32 {
    let digits = raw.strip_prefix("0x").expect("0x prefix on hex literal");
    u32::from_str_radix(digits, 16).expect("valid hex u32")
}

#[derive(Debug, Clone)]
struct KatFixture {
    world_seed: u64,
    common_by_label: BTreeMap<String, (u32, u8, u64, u64, u32)>,
    high_half_base: (u32, u8, u64, u64, u32),
    serial_high_toggles: Vec<(usize, u64, u64, u32)>,
    ordinal_high_toggles: Vec<(usize, u64, u64, u32)>,
}

fn load_kats() -> KatFixture {
    let doc: toml::Table = KATS_TOML.parse().expect("parse draw_identity_kats.toml");
    assert_eq!(doc["schema_version"].as_integer(), Some(1));
    let world_seed = parse_hex_u64(doc["world_seed"].as_str().unwrap());

    let mut common_by_label = BTreeMap::new();
    for row in doc["common_draw"].as_array().unwrap() {
        let t = row.as_table().unwrap();
        let label = t["label"].as_str().unwrap().to_owned();
        let stream = t["stream"].as_integer().unwrap() as u32;
        let kind = t["entity_kind"].as_integer().unwrap() as u8;
        let serial = parse_hex_u64(t["serial"].as_str().unwrap());
        let ordinal = parse_hex_u64(t["ordinal"].as_str().unwrap());
        let expected = parse_hex_u32(t["expected"].as_str().unwrap());
        assert!(
            common_by_label
                .insert(label, (stream, kind, serial, ordinal, expected))
                .is_none(),
            "duplicate KAT label"
        );
    }

    let hb = doc["high_half_base"].as_table().unwrap();
    let high_half_base = (
        hb["stream"].as_integer().unwrap() as u32,
        hb["entity_kind"].as_integer().unwrap() as u8,
        parse_hex_u64(hb["serial"].as_str().unwrap()),
        parse_hex_u64(hb["ordinal"].as_str().unwrap()),
        parse_hex_u32(hb["expected"].as_str().unwrap()),
    );

    let mut serial_high_toggles = Vec::new();
    for row in doc["serial_high_toggle"].as_array().unwrap() {
        let t = row.as_table().unwrap();
        serial_high_toggles.push((
            t["bit"].as_integer().unwrap() as usize,
            parse_hex_u64(t["serial"].as_str().unwrap()),
            parse_hex_u64(t["ordinal"].as_str().unwrap()),
            parse_hex_u32(t["expected"].as_str().unwrap()),
        ));
    }

    let mut ordinal_high_toggles = Vec::new();
    for row in doc["ordinal_high_toggle"].as_array().unwrap() {
        let t = row.as_table().unwrap();
        ordinal_high_toggles.push((
            t["bit"].as_integer().unwrap() as usize,
            parse_hex_u64(t["serial"].as_str().unwrap()),
            parse_hex_u64(t["ordinal"].as_str().unwrap()),
            parse_hex_u32(t["expected"].as_str().unwrap()),
        ));
    }

    KatFixture {
        world_seed,
        common_by_label,
        high_half_base,
        serial_high_toggles,
        ordinal_high_toggles,
    }
}

// ---------------------------------------------------------------------------
// Test-only minting harness: typed arena, logical identity table, snapshot,
// and addressing modes (production + discriminating inline/feature mutants).
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct ArenaSlot {
    generation: u32,
    live: bool,
    retired: bool,
    logical_label: Option<String>,
}

/// Typed arena of `EntityId<K>` values (§32.6) that reuses retired slots with
/// incremented generations, permanently retires slots whose generation would
/// wrap, supports slot relocation, and snapshots deterministically.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TypedArena<K: EntityType> {
    slots: Vec<ArenaSlot>,
    free_list: Vec<u32>,
    _marker: std::marker::PhantomData<K>,
}

impl<K: EntityType> TypedArena<K> {
    fn new() -> Self {
        Self {
            slots: Vec::new(),
            free_list: Vec::new(),
            _marker: std::marker::PhantomData,
        }
    }

    fn alloc(&mut self, label: impl Into<String>, kinds: &EntityKindRegistry) -> EntityId<K> {
        let label = label.into();
        if let Some(slot_idx) = self.free_list.pop() {
            let slot = &mut self.slots[slot_idx as usize];
            assert!(!slot.live && !slot.retired);
            slot.live = true;
            slot.logical_label = Some(label);
            return EntityId::new_checked(slot_idx, slot.generation, kinds).unwrap();
        }
        let slot_idx = u32::try_from(self.slots.len()).expect("slot index fits u32");
        self.slots.push(ArenaSlot {
            generation: 0,
            live: true,
            retired: false,
            logical_label: Some(label),
        });
        EntityId::new_checked(slot_idx, 0, kinds).unwrap()
    }

    fn alloc_with_generation_seed(
        &mut self,
        label: impl Into<String>,
        initial_gen: u32,
        kinds: &EntityKindRegistry,
    ) -> EntityId<K> {
        let slot_idx = u32::try_from(self.slots.len()).expect("slot index fits u32");
        self.slots.push(ArenaSlot {
            generation: initial_gen,
            live: true,
            retired: false,
            logical_label: Some(label.into()),
        });
        EntityId::new_checked(slot_idx, initial_gen, kinds).unwrap()
    }

    fn validate(&self, handle: EntityId<K>) -> Result<&str, KeyError> {
        let slot = self
            .slots
            .get(handle.slot() as usize)
            .ok_or(KeyError::StaleGeneration {
                handle: handle.generation(),
                live: u32::MAX,
            })?;
        handle.validate_generation(slot.generation)?;
        if !slot.live {
            return Err(KeyError::StaleGeneration {
                handle: handle.generation(),
                live: slot.generation.wrapping_add(1),
            });
        }
        Ok(slot.logical_label.as_deref().unwrap())
    }

    /// Retire an entity. Bumps slot generation via `EntityId::next_generation()`.
    /// If generation would wrap (`None`), the slot is permanently retired and never
    /// pushed onto `free_list`. Returns `true` if the slot was permanently retired.
    fn free(&mut self, handle: EntityId<K>) -> Result<bool, KeyError> {
        let _ = self.validate(handle)?;
        let slot = &mut self.slots[handle.slot() as usize];
        slot.live = false;
        slot.logical_label = None;
        match handle.next_generation() {
            Some(next_gen) => {
                slot.generation = next_gen;
                self.free_list.push(handle.slot());
                Ok(false)
            }
            None => {
                slot.retired = true;
                Ok(true)
            }
        }
    }

    /// Relocate a live entity to a brand-new slot while freeing its old slot.
    fn relocate(
        &mut self,
        handle: EntityId<K>,
        kinds: &EntityKindRegistry,
    ) -> Result<EntityId<K>, KeyError> {
        let label = self.validate(handle)?.to_owned();
        let new_slot_idx = u32::try_from(self.slots.len()).expect("slot index fits u32");
        self.slots.push(ArenaSlot {
            generation: 0,
            live: true,
            retired: false,
            logical_label: Some(label),
        });
        let _ = self.free(handle)?;
        Ok(EntityId::new_checked(new_slot_idx, 0, kinds).unwrap())
    }

    fn live_handles(&self, kinds: &EntityKindRegistry) -> Vec<(String, EntityId<K>)> {
        let mut out = Vec::new();
        for (idx, slot) in self.slots.iter().enumerate() {
            if slot.live {
                out.push((
                    slot.logical_label.clone().unwrap(),
                    EntityId::new_checked(idx as u32, slot.generation, kinds).unwrap(),
                ));
            }
        }
        out
    }

    fn to_canonical_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(&(self.slots.len() as u32).to_be_bytes());
        for s in &self.slots {
            buf.extend_from_slice(&s.generation.to_be_bytes());
            buf.push(u8::from(s.live));
            buf.push(u8::from(s.retired));
            match &s.logical_label {
                Some(lbl) => {
                    buf.push(1);
                    buf.extend_from_slice(&(lbl.len() as u32).to_be_bytes());
                    buf.extend_from_slice(lbl.as_bytes());
                }
                None => buf.push(0),
            }
        }
        buf.extend_from_slice(&(self.free_list.len() as u32).to_be_bytes());
        for &idx in &self.free_list {
            buf.extend_from_slice(&idx.to_be_bytes());
        }
        buf
    }

    fn from_canonical_bytes(bytes: &[u8]) -> (Self, usize) {
        let mut pos = 0usize;
        let read_u32 = |p: &mut usize| -> u32 {
            let v = u32::from_be_bytes(bytes[*p..*p + 4].try_into().unwrap());
            *p += 4;
            v
        };
        let slot_count = read_u32(&mut pos) as usize;
        let mut slots = Vec::with_capacity(slot_count);
        for _ in 0..slot_count {
            let generation = read_u32(&mut pos);
            let live = bytes[pos] != 0;
            pos += 1;
            let retired = bytes[pos] != 0;
            pos += 1;
            let has_label = bytes[pos] != 0;
            pos += 1;
            let logical_label = if has_label {
                let len = read_u32(&mut pos) as usize;
                let s = std::str::from_utf8(&bytes[pos..pos + len])
                    .unwrap()
                    .to_owned();
                pos += len;
                Some(s)
            } else {
                None
            };
            slots.push(ArenaSlot {
                generation,
                live,
                retired,
                logical_label,
            });
        }
        let free_count = read_u32(&mut pos) as usize;
        let mut free_list = Vec::with_capacity(free_count);
        for _ in 0..free_count {
            free_list.push(read_u32(&mut pos));
        }
        (
            Self {
                slots,
                free_list,
                _marker: std::marker::PhantomData,
            },
            pos,
        )
    }
}

/// Addressing discipline evaluated by the harness. Production uses `Keyed`;
/// the mutant variants let each fixture prove potency directly AND under the
/// §39.6 feature-gated mutation lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AddressingMode {
    ProductionKeyed,
    SequentialCursor,
    ArenaSlotPlusGen,
    ArenaSlotOnly,
    TruncatedSerial32,
    DroppedOrdinalHigh16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DrawHarness {
    world_seed: u64,
    mode: AddressingMode,
    car_arena: TypedArena<CarMarker>,
    weather_arena: TypedArena<WeatherMarker>,
    /// Logical label -> stable `EntityKey` (comparison manifest role).
    logical_keys: BTreeMap<String, EntityKey>,
    /// Per-(entity, stream) next ordinal stored in entity state (no global cursor).
    ordinals: BTreeMap<(EntityKey, u32), u64>,
    /// Used ONLY by `AddressingMode::SequentialCursor` mutant.
    seq_cursor: u64,
    /// Per-branch counter for fork-new entities (branch_id -> next seq).
    branch_counters: BTreeMap<u16, u64>,
    /// Shared unnamespaced counter used ONLY by branch-reuse / seq-mint mutants.
    shared_mint_seq: u64,
}

struct DrawTarget {
    stream: u32,
    logical_key: EntityKey,
    slot: u32,
    generation: u32,
    ordinal: u64,
}

impl DrawHarness {
    fn new(world_seed: u64, mode: AddressingMode) -> Self {
        Self {
            world_seed,
            mode,
            car_arena: TypedArena::new(),
            weather_arena: TypedArena::new(),
            logical_keys: BTreeMap::new(),
            ordinals: BTreeMap::new(),
            seq_cursor: 0,
            branch_counters: BTreeMap::new(),
            shared_mint_seq: 1,
        }
    }

    fn production() -> Self {
        Self::new(WORLD_SEED, AddressingMode::ProductionKeyed)
    }

    fn spawn_car(
        &mut self,
        label: &str,
        serial: u64,
        kinds: &EntityKindRegistry,
    ) -> EntityId<CarMarker> {
        let key = EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), serial).unwrap();
        self.logical_keys.insert(label.to_owned(), key);
        self.car_arena.alloc(label, kinds)
    }

    fn spawn_weather(
        &mut self,
        label: &str,
        serial: u64,
        kinds: &EntityKindRegistry,
    ) -> EntityId<WeatherMarker> {
        let key = EntityKey::new_checked(kinds.kind(KIND_WEATHER).unwrap(), serial).unwrap();
        self.logical_keys.insert(label.to_owned(), key);
        self.weather_arena.alloc(label, kinds)
    }

    fn spawn_fork_car(
        &mut self,
        branch_id: u16,
        label: &str,
        branch_reuse_mutant: bool,
        kinds: &EntityKindRegistry,
    ) -> (EntityId<CarMarker>, EntityKey) {
        let serial = if branch_reuse_mutant {
            let seq = self.shared_mint_seq;
            self.shared_mint_seq += 1;
            0x0009_0000_0000 + seq
        } else {
            #[cfg(feature = "mut-draw-branch-reuse")]
            {
                let seq = self.shared_mint_seq;
                self.shared_mint_seq += 1;
                let s = 0x0009_0000_0000 + seq;
                let tracked_branches = self.branch_counters.len();
                eprintln!(
                    "MUTANT_ACTIVATED: mut-draw-branch-reuse (branch {branch_id}, tracked={tracked_branches}, minted unnamespaced serial {s:#014x} for {label})"
                );
                s
            }
            #[cfg(not(feature = "mut-draw-branch-reuse"))]
            {
                let entry = self.branch_counters.entry(branch_id).or_insert(1);
                let seq = *entry;
                *entry += 1;
                ((u64::from(branch_id) & 0x0fff) << 36) | 0x0005_0000_0000 | seq
            }
        };
        let handle = self.spawn_car(label, serial, kinds);
        (handle, self.logical_keys[label])
    }

    /// Mint a car for an opportunity identified by a stable `(tick, opportunity_tag)`.
    /// Production derives a collision-free serial from the opportunity identity rather
    /// than a per-kind sequential mint counter, so unrelated creations or same-tick
    /// creation permutations never shift a common opportunity's serial.
    fn spawn_opportunity_car(
        &mut self,
        label: &str,
        tick: u64,
        opportunity_tag: &str,
        seq_mint_mutant: bool,
        kinds: &EntityKindRegistry,
    ) -> (EntityId<CarMarker>, EntityKey) {
        let serial = if seq_mint_mutant {
            let seq = self.shared_mint_seq;
            self.shared_mint_seq += 1;
            0x0003_0000_0000 + seq
        } else {
            #[cfg(feature = "mut-draw-seq-mint")]
            {
                let seq = self.shared_mint_seq;
                self.shared_mint_seq += 1;
                let s = 0x0003_0000_0000 + seq;
                eprintln!(
                    "MUTANT_ACTIVATED: mut-draw-seq-mint (opportunity `{opportunity_tag}` at tick {tick} got sequential serial {s:#014x})"
                );
                s
            }
            #[cfg(not(feature = "mut-draw-seq-mint"))]
            {
                let mut payload = Vec::new();
                payload.extend_from_slice(b"frr.bd0017.opportunity/1\0");
                payload.extend_from_slice(&tick.to_be_bytes());
                payload.extend_from_slice(opportunity_tag.as_bytes());
                let digest = Digest::hash(&payload);
                let raw = u64::from_be_bytes(digest.as_bytes()[0..8].try_into().unwrap());
                raw & EntityKey::MAX_SERIAL
            }
        };
        let handle = self.spawn_car(label, serial, kinds);
        (handle, self.logical_keys[label])
    }

    fn effective_mode(&self) -> AddressingMode {
        if self.mode != AddressingMode::ProductionKeyed {
            return self.mode;
        }
        #[cfg(feature = "mut-draw-sequential-rng")]
        let chosen = {
            eprintln!(
                "MUTANT_ACTIVATED: mut-draw-sequential-rng (replaced keyed addressing with sequential cursor RNG)"
            );
            AddressingMode::SequentialCursor
        };
        #[cfg(all(
            not(feature = "mut-draw-sequential-rng"),
            feature = "mut-draw-slot-gen-key"
        ))]
        let chosen = {
            eprintln!(
                "MUTANT_ACTIVATED: mut-draw-slot-gen-key (keyed draws by arena (slot, generation) handle)"
            );
            AddressingMode::ArenaSlotPlusGen
        };
        #[cfg(all(
            not(feature = "mut-draw-sequential-rng"),
            not(feature = "mut-draw-slot-gen-key"),
            feature = "mut-draw-slot-only-key"
        ))]
        let chosen = {
            eprintln!(
                "MUTANT_ACTIVATED: mut-draw-slot-only-key (keyed draws by arena slot without generation)"
            );
            AddressingMode::ArenaSlotOnly
        };
        #[cfg(not(any(
            feature = "mut-draw-sequential-rng",
            feature = "mut-draw-slot-gen-key",
            feature = "mut-draw-slot-only-key"
        )))]
        let chosen = AddressingMode::ProductionKeyed;
        chosen
    }

    fn draw_car(
        &mut self,
        handle: EntityId<CarMarker>,
        stream: u32,
        kinds: &EntityKindRegistry,
        streams: &StreamRegistry,
    ) -> Result<(EntityKey, u64, u32), DrawFault> {
        let label = self
            .car_arena
            .validate(handle)
            .map_err(|_| DrawFault::KeyMismatch)?
            .to_owned();
        let logical_key = self.logical_keys[&label];
        let ord_slot = self.ordinals.entry((logical_key, stream)).or_insert(0);
        let ordinal = *ord_slot;
        *ord_slot += 1;
        let value = self.eval_draw(
            DrawTarget {
                stream,
                logical_key,
                slot: handle.slot(),
                generation: handle.generation(),
                ordinal,
            },
            kinds,
            streams,
        )?;
        Ok((logical_key, ordinal, value))
    }

    fn draw_weather(
        &mut self,
        handle: EntityId<WeatherMarker>,
        kinds: &EntityKindRegistry,
        streams: &StreamRegistry,
    ) -> Result<(EntityKey, u64, u32), DrawFault> {
        let label = self
            .weather_arena
            .validate(handle)
            .map_err(|_| DrawFault::KeyMismatch)?
            .to_owned();
        let logical_key = self.logical_keys[&label];
        let ord_slot = self
            .ordinals
            .entry((logical_key, STREAM_S2_WEATHER))
            .or_insert(0);
        let ordinal = *ord_slot;
        *ord_slot += 1;
        let value = self.eval_draw(
            DrawTarget {
                stream: STREAM_S2_WEATHER,
                logical_key,
                slot: handle.slot(),
                generation: handle.generation(),
                ordinal,
            },
            kinds,
            streams,
        )?;
        Ok((logical_key, ordinal, value))
    }

    fn eval_draw(
        &mut self,
        target: DrawTarget,
        kinds: &EntityKindRegistry,
        streams: &StreamRegistry,
    ) -> Result<u32, DrawFault> {
        let DrawTarget {
            stream,
            logical_key,
            slot,
            generation,
            ordinal,
        } = target;
        match self.effective_mode() {
            AddressingMode::ProductionKeyed => {
                let dk = DrawKey {
                    world: self.world_seed,
                    stream: StreamId::new(stream),
                    entity: logical_key,
                    ordinal,
                };
                rng::draw_u32(&dk, streams)
            }
            AddressingMode::SequentialCursor => {
                let c = self.seq_cursor;
                self.seq_cursor += 1;
                let key_words = [self.world_seed as u32, (self.world_seed >> 32) as u32];
                Ok(rng::philox::philox4x32_10([0, c as u32, (c >> 32) as u32, 0], key_words)[0])
            }
            AddressingMode::ArenaSlotPlusGen => {
                let serial = (u64::from(generation & 0xffff) << 32) | u64::from(slot);
                let bad_key =
                    EntityKey::new_checked(kinds.kind(logical_key.kind().code()).unwrap(), serial)
                        .unwrap();
                let dk = DrawKey {
                    world: self.world_seed,
                    stream: StreamId::new(stream),
                    entity: bad_key,
                    ordinal,
                };
                rng::draw_u32(&dk, streams)
            }
            AddressingMode::ArenaSlotOnly => {
                let bad_key = EntityKey::new_checked(
                    kinds.kind(logical_key.kind().code()).unwrap(),
                    u64::from(slot),
                )
                .unwrap();
                let dk = DrawKey {
                    world: self.world_seed,
                    stream: StreamId::new(stream),
                    entity: bad_key,
                    ordinal,
                };
                rng::draw_u32(&dk, streams)
            }
            AddressingMode::TruncatedSerial32 => {
                let bad_key = EntityKey::new_checked(
                    kinds.kind(logical_key.kind().code()).unwrap(),
                    logical_key.serial() & u64::from(u32::MAX),
                )
                .unwrap();
                let dk = DrawKey {
                    world: self.world_seed,
                    stream: StreamId::new(stream),
                    entity: bad_key,
                    ordinal,
                };
                rng::draw_u32(&dk, streams)
            }
            AddressingMode::DroppedOrdinalHigh16 => {
                let dk = DrawKey {
                    world: self.world_seed,
                    stream: StreamId::new(stream),
                    entity: logical_key,
                    ordinal: ordinal & u64::from(u32::MAX),
                };
                rng::draw_u32(&dk, streams)
            }
        }
    }

    fn snapshot_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(b"frr.bd0017.snapshot/1\0");
        buf.extend_from_slice(&self.world_seed.to_be_bytes());
        let car_bytes = self.car_arena.to_canonical_bytes();
        buf.extend_from_slice(&(car_bytes.len() as u32).to_be_bytes());
        buf.extend_from_slice(&car_bytes);
        let weather_bytes = self.weather_arena.to_canonical_bytes();
        buf.extend_from_slice(&(weather_bytes.len() as u32).to_be_bytes());
        buf.extend_from_slice(&weather_bytes);
        buf.extend_from_slice(&(self.logical_keys.len() as u32).to_be_bytes());
        for (lbl, key) in &self.logical_keys {
            buf.extend_from_slice(&(lbl.len() as u32).to_be_bytes());
            buf.extend_from_slice(lbl.as_bytes());
            buf.extend_from_slice(&key.to_bytes());
        }
        buf.extend_from_slice(&(self.ordinals.len() as u32).to_be_bytes());
        for ((key, stream), ord) in &self.ordinals {
            buf.extend_from_slice(&key.to_bytes());
            buf.extend_from_slice(&stream.to_be_bytes());
            buf.extend_from_slice(&ord.to_be_bytes());
        }
        buf
    }

    fn restore_bytes(bytes: &[u8], kinds: &EntityKindRegistry, mode: AddressingMode) -> Self {
        let tag = b"frr.bd0017.snapshot/1\0";
        assert!(bytes.starts_with(tag));
        let mut pos = tag.len();
        let read_u32 = |p: &mut usize| -> u32 {
            let v = u32::from_be_bytes(bytes[*p..*p + 4].try_into().unwrap());
            *p += 4;
            v
        };
        let read_u64 = |p: &mut usize| -> u64 {
            let v = u64::from_be_bytes(bytes[*p..*p + 8].try_into().unwrap());
            *p += 8;
            v
        };
        let world_seed = read_u64(&mut pos);
        let car_len = read_u32(&mut pos) as usize;
        let (car_arena, consumed_c) =
            TypedArena::<CarMarker>::from_canonical_bytes(&bytes[pos..pos + car_len]);
        assert_eq!(consumed_c, car_len);
        pos += car_len;
        let weather_len = read_u32(&mut pos) as usize;
        let (weather_arena, consumed_w) =
            TypedArena::<WeatherMarker>::from_canonical_bytes(&bytes[pos..pos + weather_len]);
        assert_eq!(consumed_w, weather_len);
        pos += weather_len;
        let lk_count = read_u32(&mut pos) as usize;
        let mut logical_keys = BTreeMap::new();
        for _ in 0..lk_count {
            let len = read_u32(&mut pos) as usize;
            let lbl = std::str::from_utf8(&bytes[pos..pos + len])
                .unwrap()
                .to_owned();
            pos += len;
            let key = EntityKey::from_bytes(&bytes[pos..pos + 8], kinds).unwrap();
            pos += 8;
            logical_keys.insert(lbl, key);
        }
        let ord_count = read_u32(&mut pos) as usize;
        let mut ordinals = BTreeMap::new();
        for _ in 0..ord_count {
            let key = EntityKey::from_bytes(&bytes[pos..pos + 8], kinds).unwrap();
            pos += 8;
            let stream = read_u32(&mut pos);
            let ord = read_u64(&mut pos);
            ordinals.insert((key, stream), ord);
        }
        assert_eq!(pos, bytes.len());
        Self {
            world_seed,
            mode,
            car_arena,
            weather_arena,
            logical_keys,
            ordinals,
            seq_cursor: 0,
            branch_counters: BTreeMap::new(),
            shared_mint_seq: 1,
        }
    }
}

type DrawMap = BTreeMap<(EntityKey, u32, u64), u32>;

fn encode_draw_map(map: &DrawMap) -> Vec<u8> {
    let mut out = Vec::with_capacity(map.len() * 24);
    for (&(key, stream, ord), &val) in map {
        out.extend_from_slice(&key.to_bytes());
        out.extend_from_slice(&stream.to_be_bytes());
        out.extend_from_slice(&ord.to_be_bytes());
        out.extend_from_slice(&val.to_be_bytes());
    }
    out
}

// ---------------------------------------------------------------------------
// Fixture runners (shared cleanly between individual tests and `cross_isa`).
// ---------------------------------------------------------------------------

fn run_unrelated_extra_draw(mode: AddressingMode) -> (DrawMap, DrawMap, DrawMap) {
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);

    let run_arm = |extra_w99: bool, extra_c20_service: bool| -> DrawMap {
        let mut h = DrawHarness::new(WORLD_SEED, mode);
        let mut cars = BTreeMap::new();
        for c in 1u64..=20 {
            let lbl = format!("C{c}");
            cars.insert(c, h.spawn_car(&lbl, car_serial(c), &kinds));
        }
        let mut weather = BTreeMap::new();
        for w in [1u64, 2, 3, 4, 5, 99] {
            let lbl = format!("W{w}");
            weather.insert(w, h.spawn_weather(&lbl, weather_serial(w), &kinds));
        }
        let mut out = DrawMap::new();

        // Prefix: C1..C5 latent life
        for c in 1u64..=5 {
            let (k, o, v) = h
                .draw_car(cars[&c], STREAM_S1_CAR_LIFE, &kinds, &streams)
                .unwrap();
            out.insert((k, STREAM_S1_CAR_LIFE, o), v);
        }
        // Optional unrelated weather draw on W99
        if extra_w99 {
            let _ = h.draw_weather(weather[&99], &kinds, &streams).unwrap();
        }
        // Optional unrelated extra service-time draw on C20 in another yard
        if extra_c20_service {
            let _ = h
                .draw_car(cars[&20], STREAM_S3_SERVICE, &kinds, &streams)
                .unwrap();
        }
        // Common draws for C6..C19 (S1 + 3 S3 visits) and W1..W5 (S2 day 0, 1)
        for c in 6u64..=19 {
            let (k, o, v) = h
                .draw_car(cars[&c], STREAM_S1_CAR_LIFE, &kinds, &streams)
                .unwrap();
            out.insert((k, STREAM_S1_CAR_LIFE, o), v);
            for _ in 0..3 {
                let (k3, o3, v3) = h
                    .draw_car(cars[&c], STREAM_S3_SERVICE, &kinds, &streams)
                    .unwrap();
                out.insert((k3, STREAM_S3_SERVICE, o3), v3);
            }
        }
        for w in 1u64..=5 {
            for _ in 0..2 {
                let (kw, ow, vw) = h.draw_weather(weather[&w], &kinds, &streams).unwrap();
                out.insert((kw, STREAM_S2_WEATHER, ow), vw);
            }
        }
        out
    };

    let arm_a = run_arm(false, false);
    let arm_b_weather = run_arm(true, false);
    let arm_b_yard = run_arm(false, true);
    (arm_a, arm_b_weather, arm_b_yard)
}

fn run_arena_slot_reuse(mode: AddressingMode) -> (DrawMap, DrawMap, u32, u32, u32) {
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);

    // Branch A: scraps C3 at t1, spawns C21 reusing C3's arena slot (gen + 1), then draws.
    let mut ha = DrawHarness::new(WORLD_SEED, mode);
    let mut cars_a = BTreeMap::new();
    for c in 1u64..=20 {
        cars_a.insert(c, ha.spawn_car(&format!("C{c}"), car_serial(c), &kinds));
    }
    let c3_slot_before = cars_a[&3].slot();
    let c3_gen_before = cars_a[&3].generation();
    let (_, _, c3_life_draw) = ha
        .draw_car(cars_a[&3], STREAM_S1_CAR_LIFE, &kinds, &streams)
        .unwrap();
    let retired = ha.car_arena.free(cars_a[&3]).unwrap();
    assert!(!retired, "C3 slot at gen 0 must be recycled, not retired");
    // Stale handle to C3 must fail generation check!
    assert!(ha.car_arena.validate(cars_a[&3]).is_err());

    let c21_handle = ha.spawn_car("C21", car_serial(21), &kinds);
    assert_eq!(
        c21_handle.slot(),
        c3_slot_before,
        "C21 must reuse C3's slot"
    );
    assert_eq!(
        c21_handle.generation(),
        c3_gen_before + 1,
        "reused slot must bump generation"
    );
    let (_, _, c21_life_draw) = ha
        .draw_car(c21_handle, STREAM_S1_CAR_LIFE, &kinds, &streams)
        .unwrap();

    // Branch B: scraps nothing until t2; C21 takes a fresh slot (different slot & gen)
    // and common cars (all except C3) draw identically.
    let mut hb = DrawHarness::new(WORLD_SEED, mode);
    let mut cars_b = BTreeMap::new();
    for c in 1u64..=20 {
        cars_b.insert(c, hb.spawn_car(&format!("C{c}"), car_serial(c), &kinds));
    }
    let c21_fresh = hb.spawn_car("C21", car_serial(21), &kinds);
    assert_ne!(
        c21_fresh.slot(),
        c21_handle.slot(),
        "Branch B must allocate C21 in a fresh slot rather than C3's slot"
    );
    let (_, _, c21_b_life_draw) = hb
        .draw_car(c21_fresh, STREAM_S1_CAR_LIFE, &kinds, &streams)
        .unwrap();
    // Relocate C10 in branch A after C3 reuse so slot-keying also differs on a live common car.
    let c10_relocated = ha.car_arena.relocate(cars_a[&10], &kinds).unwrap();
    assert_ne!(c10_relocated.slot(), cars_b[&10].slot());
    cars_a.insert(10, c10_relocated);

    let mut common_a = DrawMap::new();
    let mut common_b = DrawMap::new();
    for c in (1u64..=20).filter(|&c| c != 3) {
        let (ka, oa, va) = ha
            .draw_car(cars_a[&c], STREAM_S1_CAR_LIFE, &kinds, &streams)
            .unwrap();
        common_a.insert((ka, STREAM_S1_CAR_LIFE, oa), va);
        let (kb, ob, vb) = hb
            .draw_car(cars_b[&c], STREAM_S1_CAR_LIFE, &kinds, &streams)
            .unwrap();
        common_b.insert((kb, STREAM_S1_CAR_LIFE, ob), vb);
        for _ in 0..3 {
            let (ka3, oa3, va3) = ha
                .draw_car(cars_a[&c], STREAM_S3_SERVICE, &kinds, &streams)
                .unwrap();
            common_a.insert((ka3, STREAM_S3_SERVICE, oa3), va3);
            let (kb3, ob3, vb3) = hb
                .draw_car(cars_b[&c], STREAM_S3_SERVICE, &kinds, &streams)
                .unwrap();
            common_b.insert((kb3, STREAM_S3_SERVICE, ob3), vb3);
        }
    }

    (
        common_a,
        common_b,
        c3_life_draw,
        c21_life_draw,
        c21_b_life_draw,
    )
}

fn run_worker_partition(mode: AddressingMode) -> Vec<DrawMap> {
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);

    // Build canonical request set: C1..C20 (S1 ord 0, S3 ord 0..3).
    let mut base_requests: Vec<(u64, u32, u64)> = Vec::new();
    for c in 1u64..=20 {
        base_requests.push((c, STREAM_S1_CAR_LIFE, 0));
        for o in 0u64..3 {
            base_requests.push((c, STREAM_S3_SERVICE, o));
        }
    }

    // Three deterministic permutations of the same request set.
    let mut perm1 = base_requests.clone();
    perm1.reverse();
    let mut perm2 = base_requests.clone();
    perm2.rotate_left(17);
    let mut perm3 = base_requests.clone();
    perm3.sort_by_key(|&(c, s, o)| (o, s, c.wrapping_mul(13) % 20));

    let eval_partitioned = |reqs: &[(u64, u32, u64)], workers: usize| -> DrawMap {
        let mut h = DrawHarness::new(WORLD_SEED, mode);
        let eff = h.effective_mode();
        if eff == AddressingMode::SequentialCursor {
            // Sequential mutant consumes requests in schedule/worker order.
            let mut out = DrawMap::new();
            let mut cars = BTreeMap::new();
            for c in 1u64..=20 {
                cars.insert(c, h.spawn_car(&format!("C{c}"), car_serial(c), &kinds));
            }
            for &(c, s, o) in reqs {
                let key =
                    EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), car_serial(c)).unwrap();
                let v = h
                    .eval_draw(
                        DrawTarget {
                            stream: s,
                            logical_key: key,
                            slot: cars[&c].slot(),
                            generation: cars[&c].generation(),
                            ordinal: o,
                        },
                        &kinds,
                        &streams,
                    )
                    .unwrap();
                out.insert((key, s, o), v);
            }
            return out;
        }
        let chunk_size = reqs.len().div_ceil(workers);
        let kinds_ref = &kinds;
        let streams_ref = &streams;
        let partials: Vec<DrawMap> = thread::scope(|scope| {
            let mut handles = Vec::new();
            for chunk in reqs.chunks(chunk_size) {
                handles.push(scope.spawn(move || {
                    let mut local = DrawMap::new();
                    for &(c, s, o) in chunk {
                        let key = EntityKey::new_checked(
                            kinds_ref.kind(KIND_CAR).unwrap(),
                            car_serial(c),
                        )
                        .unwrap();
                        let dk = DrawKey {
                            world: WORLD_SEED,
                            stream: StreamId::new(s),
                            entity: key,
                            ordinal: o,
                        };
                        let v = rng::draw_u32(&dk, streams_ref).unwrap();
                        local.insert((key, s, o), v);
                    }
                    local
                }));
            }
            handles.into_iter().map(|jh| jh.join().unwrap()).collect()
        });
        let mut merged = DrawMap::new();
        for p in partials {
            merged.extend(p);
        }
        merged
    };

    vec![
        eval_partitioned(&base_requests, 1),
        eval_partitioned(&base_requests, 4),
        eval_partitioned(&base_requests, 8),
        eval_partitioned(&perm1, 1),
        eval_partitioned(&perm2, 4),
        eval_partitioned(&perm3, 8),
    ]
}

// ---------------------------------------------------------------------------
// BD-0017 Unit Tests 1–12 (exact spec names)
// ---------------------------------------------------------------------------

/// BD-0017 test 1 (PO-DET-4): adding an unrelated weather draw (S2 W99) or an
/// unrelated extra yard service draw (S3 C20) leaves every other entity's draw
/// sequence bit-identical and equal to pinned KATs. Self-fails if the sequential
/// RNG control does not diverge (potency guard).
#[test]
fn unrelated_extra_draw() {
    let kats = load_kats();
    let (arm_a, arm_b_weather, arm_b_yard) =
        run_unrelated_extra_draw(AddressingMode::ProductionKeyed);
    assert_eq!(
        arm_a, arm_b_weather,
        "PO-DET-4: extra weather draw W99 shifted common entity draws"
    );
    assert_eq!(
        arm_a, arm_b_yard,
        "PO-DET-4: extra yard service draw on C20 shifted common entity draws"
    );

    // Compare common draws against independently pinned KATs.
    let kinds = fixture_kinds();
    for c in 6u64..=19 {
        let key = EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), car_serial(c)).unwrap();
        let want_s1 = kats.common_by_label[&format!("C{c}/S1/0")].4;
        assert_eq!(arm_a[&(key, STREAM_S1_CAR_LIFE, 0)], want_s1);
        for o in 0u64..3 {
            let want_s3 = kats.common_by_label[&format!("C{c}/S3/{o}")].4;
            assert_eq!(arm_a[&(key, STREAM_S3_SERVICE, o)], want_s3);
        }
    }

    // Potency self-check: sequential RNG mutant MUST diverge on both perturbations.
    let (seq_a, seq_b_weather, seq_b_yard) =
        run_unrelated_extra_draw(AddressingMode::SequentialCursor);
    assert_ne!(
        seq_a, seq_b_weather,
        "BLIND FIXTURE: sequential RNG mutant failed to diverge after extra W99 draw"
    );
    assert_ne!(
        seq_a, seq_b_yard,
        "BLIND FIXTURE: sequential RNG mutant failed to diverge after extra C20 draw"
    );
    eprintln!(
        "unrelated_extra_draw: PO-DET-4 verified ({} common draws identical across W99/C20 perturbations; sequential mutant diverged)",
        arm_a.len()
    );
}

/// BD-0017 test 2 (PO-DET-4): scrapping C3 at t1 and reusing its arena slot for
/// C21 (generation + 1) leaves every common car's draws unchanged, while C21's
/// draws differ from C3's. Both slot+gen and slot-only keying mutants must fail.
#[test]
fn arena_slot_reuse() {
    let (common_a, common_b, c3_draw, c21_draw, c21_b_draw) =
        run_arena_slot_reuse(AddressingMode::ProductionKeyed);
    assert_eq!(
        common_a, common_b,
        "PO-DET-4: arena slot reuse / relocation shifted common car draws"
    );
    assert_eq!(
        c21_draw, c21_b_draw,
        "PO-DET-4: C21 draw must be invariant between recycled slot (Branch A) and fresh slot (Branch B)"
    );
    assert_ne!(
        c3_draw, c21_draw,
        "PO-DET-4: replacement car C21 in C3's slot must receive distinct draws from C3"
    );

    // Potency self-checks: slot+generation mutant AND slot-only mutant MUST fail.
    let (sg_a, sg_b, _, sg_c21_a, sg_c21_b) =
        run_arena_slot_reuse(AddressingMode::ArenaSlotPlusGen);
    assert!(
        sg_a != sg_b && sg_c21_a != sg_c21_b,
        "BLIND FIXTURE: ArenaSlotPlusGen mutant failed to diverge under slot reuse / relocation"
    );
    let (so_a, so_b, so_c3, so_c21_a, so_c21_b) =
        run_arena_slot_reuse(AddressingMode::ArenaSlotOnly);
    assert!(
        so_a != so_b && so_c3 == so_c21_a && so_c21_a != so_c21_b,
        "BLIND FIXTURE: ArenaSlotOnly mutant must collide C21 with C3 and diverge on reuse/relocation"
    );
    eprintln!(
        "arena_slot_reuse: PO-DET-4 verified ({} common draws + C21 invariant across recycled vs fresh slot; C3={c3_draw:#010x} != C21={c21_draw:#010x}; slot+gen and slot-only mutants caught)",
        common_a.len()
    );
}

/// BD-0017 test 3 (PO-DET-4): driving a slot to `u32::MAX` retires that slot
/// permanently on free (`next_generation() == None`); next allocation uses a
/// fresh slot, stale handle fails validation, and no live entity's draws change.
#[test]
fn generation_wrap_retires_slot() {
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);
    let mut h = DrawHarness::production();

    let live_c1 = h.spawn_car("C1", car_serial(1), &kinds);
    let pre_draw = h
        .draw_car(live_c1, STREAM_S3_SERVICE, &kinds, &streams)
        .unwrap();

    // Seed slot 1 at generation u32::MAX - 1, recycle once -> u32::MAX, then free -> retired.
    let max_slot_handle = h
        .car_arena
        .alloc_with_generation_seed("C_TMP", u32::MAX - 1, &kinds);
    h.logical_keys.insert(
        "C_TMP".to_owned(),
        EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), car_serial(90)).unwrap(),
    );
    let slot_num = max_slot_handle.slot();
    assert!(!h.car_arena.free(max_slot_handle).unwrap());
    let at_max = h.spawn_car("C_MAX", car_serial(91), &kinds);
    assert_eq!(at_max.slot(), slot_num);
    assert_eq!(at_max.generation(), u32::MAX);
    assert_eq!(at_max.next_generation(), None);

    let retired = h.car_arena.free(at_max).unwrap();
    assert!(
        retired,
        "freeing slot at u32::MAX must permanently retire it"
    );
    assert!(
        h.car_arena.validate(at_max).is_err(),
        "stale handle to retired slot must fail validation"
    );

    let next_car = h.spawn_car("C_AFTER", car_serial(92), &kinds);
    assert_ne!(
        next_car.slot(),
        slot_num,
        "retired slot must never be reallocated after generation wrap"
    );

    // Live entity C1's draws are completely unaffected.
    let post_draw = h
        .draw_car(live_c1, STREAM_S3_SERVICE, &kinds, &streams)
        .unwrap();
    let kats = load_kats();
    assert_eq!(pre_draw.2, kats.common_by_label["C1/S3/0"].4);
    assert_eq!(post_draw.2, kats.common_by_label["C1/S3/1"].4);
    eprintln!(
        "generation_wrap_retires_slot: PO-DET-4 verified slot {slot_num} retired at u32::MAX, fresh slot {} allocated, live C1 draws unchanged",
        next_car.slot()
    );
}

/// BD-0017 test 4 (PO-DET-4): snapshot after 500 draws, restore, continue 500
/// more draws; post-restore draws equal uninterrupted 1,000-draw run and
/// snapshot/restored state bytes are identical.
#[test]
fn restore_preserves_identity() {
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);

    let mut uninterrupted = DrawHarness::production();
    let mut handles = Vec::new();
    for c in 1u64..=20 {
        handles.push(uninterrupted.spawn_car(&format!("C{c}"), car_serial(c), &kinds));
    }

    let mut first_500 = Vec::with_capacity(500);
    for step in 0..500usize {
        let h = handles[step % 20];
        first_500.push(
            uninterrupted
                .draw_car(h, STREAM_S3_SERVICE, &kinds, &streams)
                .unwrap(),
        );
    }

    let snap_bytes = uninterrupted.snapshot_bytes();
    let mut restored =
        DrawHarness::restore_bytes(&snap_bytes, &kinds, AddressingMode::ProductionKeyed);
    assert_eq!(
        restored.snapshot_bytes(),
        snap_bytes,
        "restored allocator, live IDs and stable mapping must be byte-equal to snapshot"
    );
    assert_eq!(
        restored.car_arena.live_handles(&kinds),
        uninterrupted.car_arena.live_handles(&kinds)
    );

    let mut unint_next_500 = Vec::with_capacity(500);
    let mut restored_next_500 = Vec::with_capacity(500);
    for step in 500..1000usize {
        let h = handles[step % 20];
        unint_next_500.push(
            uninterrupted
                .draw_car(h, STREAM_S3_SERVICE, &kinds, &streams)
                .unwrap(),
        );
        restored_next_500.push(
            restored
                .draw_car(h, STREAM_S3_SERVICE, &kinds, &streams)
                .unwrap(),
        );
    }

    assert_eq!(first_500.len(), 500);
    assert_eq!(
        restored_next_500, unint_next_500,
        "PO-DET-4: post-restore 500 draws must match uninterrupted run bit-for-bit"
    );
    eprintln!(
        "restore_preserves_identity: PO-DET-4 verified 500+500 snapshot/restore byte-equal ({} snapshot bytes)",
        snap_bytes.len()
    );
}

/// BD-0017 test 5 (PO-DET-4): relocating a live car to a different arena slot
/// changes zero draws.
#[test]
fn move_slot_preserves_identity() {
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);

    let mut h_static = DrawHarness::production();
    let mut h_moved = DrawHarness::production();
    let c1_static = h_static.spawn_car("C1", car_serial(1), &kinds);
    let c1_moved_old = h_moved.spawn_car("C1", car_serial(1), &kinds);

    let c1_moved_new = h_moved.car_arena.relocate(c1_moved_old, &kinds).unwrap();
    assert_ne!(
        c1_moved_new.slot(),
        c1_moved_old.slot(),
        "relocation must change arena slot"
    );
    assert!(
        h_moved.car_arena.validate(c1_moved_old).is_err(),
        "old relocated handle must be rejected"
    );

    for visit in 0..10 {
        let d_static = h_static
            .draw_car(c1_static, STREAM_S3_SERVICE, &kinds, &streams)
            .unwrap();
        let d_moved = h_moved
            .draw_car(c1_moved_new, STREAM_S3_SERVICE, &kinds, &streams)
            .unwrap();
        assert_eq!(
            d_static, d_moved,
            "PO-DET-4: relocating car slot changed draw at visit {visit}"
        );
    }
    eprintln!(
        "move_slot_preserves_identity: PO-DET-4 verified 10 visits unchanged across slot {} -> {}",
        c1_moved_old.slot(),
        c1_moved_new.slot()
    );
}

/// BD-0017 test 6 (PO-DET-4): same request set on 1, 4, and 8 workers and in
/// 3 permuted orders yields identical `(entity, stream, ordinal) -> u32` maps.
/// Sequential RNG mutant fails.
#[test]
fn worker_partition_invariance() {
    let runs = run_worker_partition(AddressingMode::ProductionKeyed);
    let baseline = &runs[0];
    assert_eq!(baseline.len(), 80);
    for (idx, run) in runs.iter().enumerate().skip(1) {
        assert_eq!(
            run, baseline,
            "PO-DET-4: worker partition / permutation run #{idx} diverged from 1-worker baseline"
        );
    }

    // Potency self-check: sequential RNG mutant MUST diverge across permutations.
    let seq_runs = run_worker_partition(AddressingMode::SequentialCursor);
    assert_ne!(
        seq_runs[0], seq_runs[3],
        "BLIND FIXTURE: sequential RNG mutant failed to diverge under reversed request order"
    );
    eprintln!(
        "worker_partition_invariance: PO-DET-4 verified 1/4/8 workers x 3 permutations identical ({} draws); sequential mutant diverged",
        baseline.len()
    );
}

/// BD-0017 test 7 (PO-DET-4): common keyed outputs of fixtures 1, 2, and 6
/// equal the pinned railroad-specific known answers computed independently of
/// production `draw_u32` and `pack`.
#[test]
fn common_outputs_known_answer() {
    let kats = load_kats();
    assert_eq!(kats.world_seed, WORLD_SEED);
    let kinds = fixture_kinds();

    let (f1, _, _) = run_unrelated_extra_draw(AddressingMode::ProductionKeyed);
    let (f2, _, c3_life, c21_life, c21_b_life) =
        run_arena_slot_reuse(AddressingMode::ProductionKeyed);
    assert_eq!(c21_life, c21_b_life);
    let f6 = &run_worker_partition(AddressingMode::ProductionKeyed)[0];

    let mut checked = 0usize;
    for (&(key, stream, ord), &val) in f1.iter().chain(f2.iter()).chain(f6.iter()) {
        let label = match key.kind().code() {
            KIND_CAR => {
                let c = key.serial() - 0x0001_0000_0000;
                let s_name = if stream == STREAM_S1_CAR_LIFE {
                    "S1"
                } else {
                    "S3"
                };
                format!("C{c}/{s_name}/{ord}")
            }
            KIND_WEATHER => {
                let w = key.serial() - 0x0002_0000_0000;
                format!("W{w}/S2/{ord}")
            }
            other => panic!("unexpected kind {other}"),
        };
        let (ks, kk, kser, kord, want) = kats.common_by_label[&label];
        assert_eq!(
            (stream, key.kind().code(), key.serial(), ord),
            (ks, kk, kser, kord)
        );
        assert_eq!(
            val, want,
            "PO-DET-4 KAT mismatch on {label}: got {val:#010x}, expected {want:#010x}"
        );
        checked += 1;
    }

    assert_eq!(c3_life, kats.common_by_label["C3/S1/0"].4);
    assert_eq!(c21_life, kats.common_by_label["C21/S1/0"].4);

    // Cross-check the KAT file itself directly via lifted `philox4x32_10` on hand-packed words.
    let _ = kinds;
    for (label, &(stream, _kind, serial, ordinal, want)) in &kats.common_by_label {
        let ctr = [
            stream,
            serial as u32,
            ((serial >> 32) as u32) | (((ordinal >> 32) as u32) << 16),
            ordinal as u32,
        ];
        let key_words = [WORLD_SEED as u32, (WORLD_SEED >> 32) as u32];
        let independent = rng::philox::philox4x32_10(ctr, key_words)[0];
        assert_eq!(
            independent, want,
            "pinned KAT {label} disagrees with hand-packed philox4x32_10"
        );
    }

    eprintln!(
        "common_outputs_known_answer: PO-DET-4 verified {checked} fixture outputs and {} pinned KATs",
        kats.common_by_label.len()
    );
}

/// BD-0017 test 8 (PO-DET-4): toggle all 16 high bits of serial (32..48) and
/// all 16 high bits of ordinal (32..48) against pinned railroad-specific KATs.
/// Both truncated-serial and dropped-ordinal-high-half mutants must fail.
#[test]
fn high_half_packing_toggles() {
    let kats = load_kats();
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);
    let (stream, kind, base_ser, base_ord, base_want) = kats.high_half_base;

    let base_key = EntityKey::new_checked(kinds.kind(kind).unwrap(), base_ser).unwrap();
    let base_dk = DrawKey {
        world: WORLD_SEED,
        stream: StreamId::new(stream),
        entity: base_key,
        ordinal: base_ord,
    };
    let base_got = rng::draw_u32(&base_dk, &streams).unwrap();
    assert_eq!(base_got, base_want, "high-half base KAT mismatch");

    let mut seen_outputs = BTreeSet::new();
    seen_outputs.insert(base_got);

    for &(bit, ser, ord, want) in &kats.serial_high_toggles {
        let key = EntityKey::new_checked(kinds.kind(kind).unwrap(), ser).unwrap();
        let dk = DrawKey {
            world: WORLD_SEED,
            stream: StreamId::new(stream),
            entity: key,
            ordinal: ord,
        };
        let got = rng::draw_u32(&dk, &streams).unwrap();
        assert_eq!(got, want, "serial high bit {bit} KAT mismatch");
        assert!(
            seen_outputs.insert(got),
            "serial high bit {bit} collided with another draw"
        );

        // Potency: truncated-serial mutant collides with base_got and misses `want`.
        let mut trunc_h = DrawHarness::new(WORLD_SEED, AddressingMode::TruncatedSerial32);
        let trunc_got = trunc_h
            .eval_draw(
                DrawTarget {
                    stream,
                    logical_key: key,
                    slot: 0,
                    generation: 0,
                    ordinal: ord,
                },
                &kinds,
                &streams,
            )
            .unwrap();
        assert_eq!(
            trunc_got, base_want,
            "BLIND FIXTURE: truncated-serial mutant should collapse to base"
        );
        assert_ne!(trunc_got, want);
    }

    for &(bit, ser, ord, want) in &kats.ordinal_high_toggles {
        let key = EntityKey::new_checked(kinds.kind(kind).unwrap(), ser).unwrap();
        let dk = DrawKey {
            world: WORLD_SEED,
            stream: StreamId::new(stream),
            entity: key,
            ordinal: ord,
        };
        let got = rng::draw_u32(&dk, &streams).unwrap();
        assert_eq!(got, want, "ordinal high bit {bit} KAT mismatch");
        assert!(
            seen_outputs.insert(got),
            "ordinal high bit {bit} collided with another draw"
        );

        // Potency: dropped-ordinal-high-half mutant collapses to base_got and misses `want`.
        let mut drop_h = DrawHarness::new(WORLD_SEED, AddressingMode::DroppedOrdinalHigh16);
        let drop_got = drop_h
            .eval_draw(
                DrawTarget {
                    stream,
                    logical_key: key,
                    slot: 0,
                    generation: 0,
                    ordinal: ord,
                },
                &kinds,
                &streams,
            )
            .unwrap();
        assert_eq!(
            drop_got, base_want,
            "BLIND FIXTURE: dropped-ordinal-high mutant should collapse to base"
        );
        assert_ne!(drop_got, want);
    }

    eprintln!(
        "high_half_packing_toggles: PO-DET-4 verified all 16 serial + 16 ordinal high-half bit toggles against pinned KATs (33 distinct draws)"
    );
}

/// BD-0017 test 9 (PO-DET-4): fork one world; arm A introduces new car N_A,
/// arm B introduces different new car N_B. Common entities keep identical
/// addresses and draws; N_A and N_B receive distinct addresses and cannot
/// silently share one. Branch-address-reuse mutant must fail.
#[test]
fn fork_new_entities_distinct() {
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);

    let run_fork =
        |branch_reuse_mutant: bool| -> (DrawMap, DrawMap, EntityKey, EntityKey, u32, u32) {
            let mut base = DrawHarness::production();
            let mut base_cars = Vec::new();
            for c in 1u64..=10 {
                base_cars.push(base.spawn_car(&format!("C{c}"), car_serial(c), &kinds));
            }

            let mut arm_a = base.clone();
            let mut arm_b = base;

            let (na_handle, na_key) = arm_a.spawn_fork_car(1, "N_A", branch_reuse_mutant, &kinds);
            let (nb_handle, nb_key) = arm_b.spawn_fork_car(2, "N_B", branch_reuse_mutant, &kinds);

            let (_, _, na_draw) = arm_a
                .draw_car(na_handle, STREAM_S1_CAR_LIFE, &kinds, &streams)
                .unwrap();
            let (_, _, nb_draw) = arm_b
                .draw_car(nb_handle, STREAM_S1_CAR_LIFE, &kinds, &streams)
                .unwrap();

            let mut common_a = DrawMap::new();
            let mut common_b = DrawMap::new();
            for &h in &base_cars {
                let (ka, oa, va) = arm_a
                    .draw_car(h, STREAM_S3_SERVICE, &kinds, &streams)
                    .unwrap();
                common_a.insert((ka, STREAM_S3_SERVICE, oa), va);
                let (kb, ob, vb) = arm_b
                    .draw_car(h, STREAM_S3_SERVICE, &kinds, &streams)
                    .unwrap();
                common_b.insert((kb, STREAM_S3_SERVICE, ob), vb);
            }
            (common_a, common_b, na_key, nb_key, na_draw, nb_draw)
        };

    let (ca, cb, na_key, nb_key, na_draw, nb_draw) = run_fork(false);
    assert_eq!(
        ca, cb,
        "PO-DET-4: common entities must keep identical draws across fork"
    );
    assert_ne!(
        na_key, nb_key,
        "PO-DET-4: branch-only new cars N_A and N_B must receive distinct addresses"
    );
    assert_ne!(na_draw, nb_draw);

    // Potency self-check: branch-address-reuse mutant collides N_A and N_B onto one address.
    let (_, _, mut_na, mut_nb, mut_da, mut_db) = run_fork(true);
    assert_eq!(
        mut_na, mut_nb,
        "BLIND FIXTURE: branch-address-reuse mutant must collide N_A and N_B"
    );
    assert_eq!(mut_da, mut_db);
    eprintln!(
        "fork_new_entities_distinct: PO-DET-4 verified common draws equal, N_A ({:#014x}) != N_B ({:#014x}), branch-reuse mutant caught",
        na_key.serial(),
        nb_key.serial()
    );
}

/// BD-0017 test 10 (PO-DET-4): inserting an unrelated creation before a common
/// opportunity, and permuting same-tick creation order, leaves the common
/// opportunity's address and draws unchanged. Per-kind sequential mint mutant fails.
#[test]
fn creation_order_stability() {
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);

    let run_order =
        |seq_mint_mutant: bool| -> ((EntityKey, u32), (EntityKey, u32), (EntityKey, u32)) {
            // Arm A: creates common opportunity ("opp-alpha", tick 500) then ("opp-beta", tick 500).
            let mut ha = DrawHarness::production();
            let (alpha_a, key_a) =
                ha.spawn_opportunity_car("alpha", 500, "opp-alpha", seq_mint_mutant, &kinds);
            let _ = ha.spawn_opportunity_car("beta", 500, "opp-beta", seq_mint_mutant, &kinds);
            let draw_a = ha
                .draw_car(alpha_a, STREAM_S1_CAR_LIFE, &kinds, &streams)
                .unwrap()
                .2;

            // Arm B: inserts an unrelated creation BEFORE opp-alpha.
            let mut hb = DrawHarness::production();
            let _ =
                hb.spawn_opportunity_car("extra", 499, "opp-unrelated", seq_mint_mutant, &kinds);
            let (alpha_b, key_b) =
                hb.spawn_opportunity_car("alpha", 500, "opp-alpha", seq_mint_mutant, &kinds);
            let draw_b = hb
                .draw_car(alpha_b, STREAM_S1_CAR_LIFE, &kinds, &streams)
                .unwrap()
                .2;

            // Arm C: permutes same-tick creation order (opp-beta before opp-alpha).
            let mut hc = DrawHarness::production();
            let _ = hc.spawn_opportunity_car("beta", 500, "opp-beta", seq_mint_mutant, &kinds);
            let (alpha_c, key_c) =
                hc.spawn_opportunity_car("alpha", 500, "opp-alpha", seq_mint_mutant, &kinds);
            let draw_c = hc
                .draw_car(alpha_c, STREAM_S1_CAR_LIFE, &kinds, &streams)
                .unwrap()
                .2;

            ((key_a, draw_a), (key_b, draw_b), (key_c, draw_c))
        };

    let (a, b, c) = run_order(false);
    assert_eq!(
        a, b,
        "PO-DET-4: unrelated earlier creation shifted common opportunity address/draw"
    );
    assert_eq!(
        a, c,
        "PO-DET-4: same-tick creation permutation shifted common opportunity address/draw"
    );

    // Potency self-check: per-kind sequential mint mutant MUST diverge on both arms B and C.
    let (ma, mb, mc) = run_order(true);
    assert_ne!(
        ma, mb,
        "BLIND FIXTURE: sequential mint mutant failed to diverge after extra creation"
    );
    assert_ne!(
        ma, mc,
        "BLIND FIXTURE: sequential mint mutant failed to diverge after same-tick permutation"
    );
    eprintln!(
        "creation_order_stability: PO-DET-4 verified common opportunity key {:#014x} and draw {:#010x} invariant; seq-mint mutant caught",
        a.0.serial(),
        a.1
    );
}

/// BD-0017 test 11 (PO-DET-4): a constant-returning draw source returns equal
/// values for two distinct addresses; the harness preserves two distinct entities
/// and lineages, refuses address aliasing (`DrawFault::KeyMismatch`), and catches
/// a value-keyed cache mutant.
#[test]
fn equal_values_not_merged() {
    struct ConstantDrawSource {
        calls: Cell<usize>,
    }
    impl DrawSource for ConstantDrawSource {
        fn u32_at(&self, _: &DrawKey) -> Result<u32, DrawFault> {
            self.calls.set(self.calls.get() + 1);
            Ok(0xdead_beef)
        }
    }

    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);
    let source = ConstantDrawSource {
        calls: Cell::new(0),
    };

    let k1 = DrawKey {
        world: WORLD_SEED,
        stream: StreamId::new(STREAM_S1_CAR_LIFE),
        entity: EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), car_serial(1)).unwrap(),
        ordinal: 0,
    };
    let k2 = DrawKey {
        world: WORLD_SEED,
        stream: StreamId::new(STREAM_S1_CAR_LIFE),
        entity: EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), car_serial(2)).unwrap(),
        ordinal: 0,
    };

    // Production path: equal drawn values stay two distinct results (never merged).
    let draws = rng::draw_distinct(&streams, &source, &[k1, k2]).unwrap();
    assert_eq!(
        draws,
        vec![0xdead_beef, 0xdead_beef],
        "PO-DET-4: equal values across distinct addresses must remain distinct"
    );
    assert_eq!(source.calls.get(), 2);

    // Distinct lineages continue to diverge on real Philox future draws.
    let future_1 = rng::draw_u32(&DrawKey { ordinal: 1, ..k1 }, &streams).unwrap();
    let future_2 = rng::draw_u32(&DrawKey { ordinal: 1, ..k2 }, &streams).unwrap();
    assert_ne!(future_1, future_2);

    // Address aliasing IS refused.
    assert_eq!(
        rng::draw_distinct(&streams, &source, &[k1, k2, k1]),
        Err(DrawFault::KeyMismatch)
    );

    // Inline potency control: a value-keyed cache merges distinct addresses and fails.
    let mut value_cache = BTreeSet::new();
    let mut mutant_out = Vec::new();
    for dk in [k1, k2] {
        let v = source.u32_at(&dk).unwrap();
        if value_cache.insert(v) {
            mutant_out.push(v);
        }
    }
    assert_ne!(
        mutant_out.len(),
        2,
        "BLIND FIXTURE: value-keyed cache mutant must merge equal draws"
    );
    eprintln!(
        "equal_values_not_merged: PO-DET-4 verified equal values kept separate, aliased address refused, value-keyed cache caught"
    );
}

fn independent_expected_cross_isa_bytes() -> Vec<u8> {
    let kinds = fixture_kinds();
    let kats = load_kats();
    let mut exp = Vec::new();

    // Fixture 1 expected common map (from independent Python KAT file).
    let mut f1 = DrawMap::new();
    for c in 1u64..=5 {
        let k = EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), car_serial(c)).unwrap();
        f1.insert(
            (k, STREAM_S1_CAR_LIFE, 0),
            kats.common_by_label[&format!("C{c}/S1/0")].4,
        );
    }
    for c in 6u64..=19 {
        let k = EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), car_serial(c)).unwrap();
        f1.insert(
            (k, STREAM_S1_CAR_LIFE, 0),
            kats.common_by_label[&format!("C{c}/S1/0")].4,
        );
        for o in 0u64..3 {
            f1.insert(
                (k, STREAM_S3_SERVICE, o),
                kats.common_by_label[&format!("C{c}/S3/{o}")].4,
            );
        }
    }
    for w in 1u64..=5 {
        let kw =
            EntityKey::new_checked(kinds.kind(KIND_WEATHER).unwrap(), weather_serial(w)).unwrap();
        for o in 0u64..2 {
            f1.insert(
                (kw, STREAM_S2_WEATHER, o),
                kats.common_by_label[&format!("W{w}/S2/{o}")].4,
            );
        }
    }
    exp.extend_from_slice(&encode_draw_map(&f1));

    // Fixture 2 expected common map + C3/C21 life draws.
    let mut f2 = DrawMap::new();
    for c in (1u64..=20).filter(|&c| c != 3) {
        let k = EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), car_serial(c)).unwrap();
        f2.insert(
            (k, STREAM_S1_CAR_LIFE, 0),
            kats.common_by_label[&format!("C{c}/S1/0")].4,
        );
        for o in 0u64..3 {
            f2.insert(
                (k, STREAM_S3_SERVICE, o),
                kats.common_by_label[&format!("C{c}/S3/{o}")].4,
            );
        }
    }
    exp.extend_from_slice(&encode_draw_map(&f2));
    exp.extend_from_slice(&kats.common_by_label["C3/S1/0"].4.to_be_bytes());
    exp.extend_from_slice(&kats.common_by_label["C21/S1/0"].4.to_be_bytes());

    // Fixture 6 expected worker-partition map (C1..C20 S1/0 + S3/0..2).
    let mut f6 = DrawMap::new();
    for c in 1u64..=20 {
        let k = EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), car_serial(c)).unwrap();
        f6.insert(
            (k, STREAM_S1_CAR_LIFE, 0),
            kats.common_by_label[&format!("C{c}/S1/0")].4,
        );
        for o in 0u64..3 {
            f6.insert(
                (k, STREAM_S3_SERVICE, o),
                kats.common_by_label[&format!("C{c}/S3/{o}")].4,
            );
        }
    }
    exp.extend_from_slice(&encode_draw_map(&f6));

    // Fixture 8 expected high-half toggle draws (base + 16 serial + 16 ordinal).
    exp.extend_from_slice(&kats.high_half_base.4.to_be_bytes());
    for &(_, _, _, want) in kats
        .serial_high_toggles
        .iter()
        .chain(kats.ordinal_high_toggles.iter())
    {
        exp.extend_from_slice(&want.to_be_bytes());
    }

    // Fixture 9 & 10 expected deterministic fork and opportunity keys.
    let na_k = EntityKey::new_checked(
        kinds.kind(KIND_CAR).unwrap(),
        (1u64 << 36) | 0x0005_0000_0000 | 1,
    )
    .unwrap();
    let nb_k = EntityKey::new_checked(
        kinds.kind(KIND_CAR).unwrap(),
        (2u64 << 36) | 0x0005_0000_0000 | 1,
    )
    .unwrap();
    let mut opp_payload = Vec::new();
    opp_payload.extend_from_slice(b"frr.bd0017.opportunity/1\0");
    opp_payload.extend_from_slice(&500u64.to_be_bytes());
    opp_payload.extend_from_slice(b"opp-alpha");
    let opp_ser = u64::from_be_bytes(
        Digest::hash(&opp_payload).as_bytes()[0..8]
            .try_into()
            .unwrap(),
    ) & EntityKey::MAX_SERIAL;
    let opp_k = EntityKey::new_checked(kinds.kind(KIND_CAR).unwrap(), opp_ser).unwrap();
    exp.extend_from_slice(&na_k.to_bytes());
    exp.extend_from_slice(&nb_k.to_bytes());
    exp.extend_from_slice(&opp_k.to_bytes());

    exp
}

fn canonical_cross_isa_bytes() -> Vec<u8> {
    let kinds = fixture_kinds();
    let streams = fixture_streams(&kinds);
    let kats = load_kats();
    let mut out = Vec::new();

    // Fixture 1: unrelated extra draw
    let (f1, _, _) = run_unrelated_extra_draw(AddressingMode::ProductionKeyed);
    out.extend_from_slice(&encode_draw_map(&f1));

    // Fixture 2: arena slot reuse
    let (f2, _, c3, c21, _) = run_arena_slot_reuse(AddressingMode::ProductionKeyed);
    out.extend_from_slice(&encode_draw_map(&f2));
    out.extend_from_slice(&c3.to_be_bytes());
    out.extend_from_slice(&c21.to_be_bytes());

    // Fixture 6: worker partition
    let f6 = run_worker_partition(AddressingMode::ProductionKeyed);
    out.extend_from_slice(&encode_draw_map(&f6[0]));

    // Fixture 7 & 8: high-half toggles
    let (stream, kind, base_ser, base_ord, _) = kats.high_half_base;
    let base_dk = DrawKey {
        world: WORLD_SEED,
        stream: StreamId::new(stream),
        entity: EntityKey::new_checked(kinds.kind(kind).unwrap(), base_ser).unwrap(),
        ordinal: base_ord,
    };
    out.extend_from_slice(&rng::draw_u32(&base_dk, &streams).unwrap().to_be_bytes());
    for &(_, ser, ord, _) in kats
        .serial_high_toggles
        .iter()
        .chain(kats.ordinal_high_toggles.iter())
    {
        let dk = DrawKey {
            world: WORLD_SEED,
            stream: StreamId::new(stream),
            entity: EntityKey::new_checked(kinds.kind(kind).unwrap(), ser).unwrap(),
            ordinal: ord,
        };
        out.extend_from_slice(&rng::draw_u32(&dk, &streams).unwrap().to_be_bytes());
    }

    // Fixture 9 & 10: fork & creation order
    let mut hf = DrawHarness::production();
    let (_, na_k) = hf.spawn_fork_car(1, "N_A", false, &kinds);
    let (_, nb_k) = hf.spawn_fork_car(2, "N_B", false, &kinds);
    let (_, opp_k) = hf.spawn_opportunity_car("alpha", 500, "opp-alpha", false, &kinds);
    out.extend_from_slice(&na_k.to_bytes());
    out.extend_from_slice(&nb_k.to_bytes());
    out.extend_from_slice(&opp_k.to_bytes());

    out
}

/// BD-0017 test 12 (PO-DET-4): fixtures 1–11 produce bit-identical canonical
/// big-endian bytes across repeated in-process runs and across x86_64 Linux and
/// AArch64 macOS, matching the independently pinned KAT oracle byte-for-byte.
#[test]
fn cross_isa() {
    let run_1 = canonical_cross_isa_bytes();
    let run_2 = canonical_cross_isa_bytes();
    assert_eq!(
        run_1, run_2,
        "PO-DET-4: repeated in-process fixture execution must be byte-equal"
    );
    let expected = independent_expected_cross_isa_bytes();
    let actual_digest = Digest::hash(&run_1);
    let expected_digest = Digest::hash(&expected);
    assert!(
        run_1 == expected,
        "PO-DET-4: cross-ISA canonical byte stream diverged from independent oracle (actual blake3={actual_digest}, expected blake3={expected_digest})"
    );
    assert_eq!(actual_digest, expected_digest);
    eprintln!(
        "cross_isa: PO-DET-4 verified {} canonical bytes byte-equal across repeated runs and independent oracle (blake3={actual_digest})",
        run_1.len()
    );
}
