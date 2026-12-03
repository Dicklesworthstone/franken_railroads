//! Synthetic laws/card references exercise the substrate; none is a live model card.
use frr_core::{
    Digest,
    ids::CardRef,
    key::{EntityId, EntityKey, EntityKindRegistry, EntityType, KeyError},
    rng::{
        self, ColourTag, DrawFault, DrawKey, DrawSource, IntQuantileTable, OrdinalLawId,
        QuantileFault, QuantizerId, RegistryFault, ResolvedStream, StreamId, StreamMeaning,
        StreamRegistry, StreamSpec, UsageUnit,
    },
};
use std::{cell::Cell, collections::BTreeMap};

fn kinds() -> &'static EntityKindRegistry {
    EntityKindRegistry::built_in().unwrap()
}

fn synthetic_stream(id: u32, quantiles: Option<Digest>) -> ResolvedStream {
    synthetic_keyed_stream(id, 3, 1, quantiles)
}

fn synthetic_keyed_stream(
    id: u32,
    kind: u8,
    ordinal_law: u16,
    quantiles: Option<Digest>,
) -> ResolvedStream {
    ResolvedStream::from_spec(
        StreamSpec {
            id: StreamId::new(id),
            meaning: "synthetic test visits",
            keyed_by: kinds().kind(kind).unwrap(),
            exogenous: false,
            unit: UsageUnit::Days,
            card: CardRef::from_digest(Digest::from_bytes([0x55; 32])),
            colour: ColourTag::Unrated,
            beyond_card: false,
        },
        StreamMeaning {
            draws: "synthetic visit duration".into(),
            consumer: "rng integration tests".into(),
        },
        OrdinalLawId::new(ordinal_law),
        quantiles,
    )
    .unwrap()
}

fn registry() -> StreamRegistry {
    StreamRegistry::new(
        kinds(),
        [(
            OrdinalLawId::new(1),
            "synthetic entity visit ordinal".into(),
        )],
        [synthetic_stream(7, None)],
    )
    .unwrap()
}

fn key(serial: u64, ordinal: u64) -> DrawKey {
    DrawKey {
        world: 0x0123_4567_89ab_cdef,
        stream: StreamId::new(7),
        entity: EntityKey::new_checked(kinds().kind(3).unwrap(), serial).unwrap(),
        ordinal,
    }
}

fn linear_values() -> Box<[i64]> {
    (0..4097)
        .map(|i| i * 1000)
        .collect::<Vec<i64>>()
        .into_boxed_slice()
}

fn admitted(values: Box<[i64]>) -> IntQuantileTable {
    let law = QuantizerId::LINEAR_4097_FLOOR;
    let digest = IntQuantileTable::content_digest(&values, law).unwrap();
    IntQuantileTable::new(values, law, digest).unwrap()
}

#[test]
fn packing_known_answer() {
    let registry = registry();
    let at = key(0x0000_abcd_1234_5678, 0x0000_00ef_0000_0009);
    assert_eq!(
        rng::pack(&at, &registry).unwrap(),
        ([7, 0x1234_5678, 0x00ef_abcd, 9], [0x89ab_cdef, 0x0123_4567])
    );
    // Independently evaluated with the scalar Random123 equations in Python,
    // after checking that evaluator against the three lifted public KATs.
    assert_eq!(rng::draw_u32(&at, &registry), Ok(0x7844_8b79));
    assert_eq!(
        registry.u32_at(&at),
        registry.u32_at(&at),
        "replay is legitimate"
    );
    let boundary = key(EntityKey::MAX_SERIAL, EntityKey::MAX_SERIAL);
    assert_eq!(
        registry.pack(&boundary).unwrap().0,
        [7, u32::MAX, u32::MAX, u32::MAX]
    );
    eprintln!(
        "packing_known_answer: hand-written counter, key order, word-zero and 48-bit boundaries"
    );
}

#[test]
fn packing_high_half_toggles() {
    let registry = registry();
    // Fixed independent evaluations, never computed by pack or the Rust core.
    let serial_draws = [
        0xa8340807, 0x4922feb1, 0xbb19407c, 0x778317b5, 0x603589e3, 0x28e1fa70, 0x20d60317,
        0xd4acf238, 0xd371e999, 0xab0673a6, 0x1b38d819, 0x1fbf32c5, 0x4f202498, 0xfe69fdec,
        0xaaa1cf54, 0x3f8a548e,
    ];
    let ordinal_draws = [
        0x08118f56, 0x403a55eb, 0xe4ff7df4, 0x7237e25e, 0xbad5351b, 0x48b8a676, 0xd12a28be,
        0x8b9a91a7, 0xaf7605cf, 0x6c77f45b, 0xb8070aeb, 0x5e486d32, 0xd0b3886d, 0xe77fe136,
        0x3b76f5f7, 0x8adf7364,
    ];
    assert_eq!(registry.draw_u32(&key(0x1234_5678, 9)), Ok(0xfd0c_865b));
    for bit in 0..16 {
        let serial = key(0x1234_5678 | (1u64 << (32 + bit)), 9);
        assert_eq!(
            registry.pack(&serial).unwrap().0,
            [7, 0x1234_5678, 1 << bit, 9]
        );
        assert_eq!(
            registry.draw_u32(&serial),
            Ok(serial_draws[bit]),
            "serial high bit {bit}"
        );
        let ordinal = key(0x1234_5678, 9 | (1u64 << (32 + bit)));
        assert_eq!(
            registry.pack(&ordinal).unwrap().0,
            [7, 0x1234_5678, 1 << (16 + bit), 9]
        );
        assert_eq!(
            registry.draw_u32(&ordinal),
            Ok(ordinal_draws[bit]),
            "ordinal high bit {bit}"
        );
    }
    eprintln!("packing_high_half_toggles: all 32 high-half bits preserve their prescribed address");
}

#[test]
fn range_refusals() {
    let registry = registry();
    assert_eq!(
        EntityKey::new_checked(kinds().kind(3).unwrap(), 1 << 48),
        Err(KeyError::SerialOutOfRange(1 << 48)),
        "serial overflow is refused before a DrawKey can exist"
    );
    assert_eq!(
        registry.u32_at(&key(1, 1 << 48)),
        Err(DrawFault::OrdinalOutOfRange)
    );
    assert_eq!(
        registry.u32_at(&key(1, u64::MAX)),
        Err(DrawFault::OrdinalOutOfRange)
    );
    let mut at = key(1, 0);
    at.stream = StreamId::new(8);
    assert_eq!(registry.u32_at(&at), Err(DrawFault::UnregisteredStream));
    at.stream = StreamId::new(7);
    at.entity = EntityKey::new_checked(kinds().kind(2).unwrap(), 1).unwrap();
    assert_eq!(registry.u32_at(&at), Err(DrawFault::KeyMismatch));
    eprintln!(
        "range_refusals: mint bound, ordinal bound, unknown stream and wrong kind all refused"
    );
}

#[test]
fn equal_values_distinct_addresses() {
    struct ConstantSource {
        calls: Cell<usize>,
    }
    impl DrawSource for ConstantSource {
        fn u32_at(&self, _: &DrawKey) -> Result<u32, DrawFault> {
            self.calls.set(self.calls.get() + 1);
            Ok(42)
        }
    }
    let registry = registry();
    let source = ConstantSource {
        calls: Cell::new(0),
    };
    let first = key(1, 0);
    let second = key(2, 0);
    assert_eq!(
        rng::draw_distinct(&registry, &source, &[first, second]),
        Ok(vec![42, 42])
    );
    assert_eq!(
        source.calls.get(),
        2,
        "equal values remain distinct requests"
    );
    assert_eq!(
        rng::draw_distinct(&registry, &source, &[first, second, first]),
        Err(DrawFault::KeyMismatch)
    );
    assert_eq!(
        source.calls.get(),
        2,
        "an aliased batch fails before requesting values"
    );
    let mut other_world = first;
    other_world.world ^= 1u64 << 63;
    assert_eq!(
        rng::draw_distinct(&registry, &source, &[first, other_world]),
        Ok(vec![42, 42])
    );
    eprintln!("equal_values_distinct_addresses: repeated values survive, repeated addresses fail");
}

#[test]
fn permutation_extra_draw_and_slot_reuse_leave_common_draws_unchanged() {
    struct Car;
    impl EntityType for Car {
        const KIND: u8 = 3;
    }
    let registry = registry();
    let requests: Vec<_> = (0..32).map(|i| key((i << 32) | 17, i << 32)).collect();
    let baseline: BTreeMap<_, _> = requests
        .iter()
        .map(|at| (*at, registry.u32_at(at).unwrap()))
        .collect();
    let original_handle = EntityId::<Car>::new_checked(9, 1, kinds()).unwrap();
    let recycled_handle = EntityId::<Car>::new_checked(9, 2, kinds()).unwrap();
    let moved_handle = EntityId::<Car>::new_checked(53, 7, kinds()).unwrap();
    assert_ne!(original_handle, recycled_handle);
    assert_ne!(original_handle, moved_handle);
    for shift in 0..requests.len() {
        let mut reordered = requests.clone();
        reordered.rotate_left(shift);
        if shift % 2 == 1 {
            reordered.reverse();
        }
        let _unrelated = registry.u32_at(&key(0xffff_abcd_0001, 15)).unwrap();
        let outputs = rng::draw_distinct(&registry, &registry, &reordered).unwrap();
        let observed: BTreeMap<_, _> = reordered.into_iter().zip(outputs).collect();
        assert_eq!(observed, baseline);
    }
    // The arena binding can change while the persisted logical identity remains
    // fixed. No conversion from any of these handles is accepted by DrawKey.
    let logical = requests[0];
    let bindings = [
        (original_handle, logical),
        (recycled_handle, logical),
        (moved_handle, logical),
    ];
    for (_, at) in bindings {
        assert_eq!(registry.u32_at(&at), Ok(baseline[&logical]));
    }
    eprintln!("permutation/slot-reuse: 32 orderings, an extra draw and three arena bindings agree");
}

fn synthetic_toml() -> String {
    let profile = rng::STREAMS_TOML
        .replace("ordinal_law = []", "")
        .replace("stream = []", "");
    format!(
        r#"{profile}
[[ordinal_law]]
id = 1
meaning = "synthetic entity visit ordinal"

[[stream]]
id = 7
meaning = "synthetic test visits"
draws = "synthetic visit duration"
consumer = "rng integration tests"
keyed_by = 3
exogenous = false
unit = "days"
card = "{}"
colour = "unrated"
beyond_card = false
ordinal_law = 1
"#,
        "55".repeat(32)
    )
}

#[test]
fn registry_admission_and_pinned_profile() {
    let empty = StreamRegistry::from_toml(rng::STREAMS_TOML, kinds()).unwrap();
    assert_eq!(
        empty.streams().count(),
        0,
        "no invented live cards in the checked-in registry"
    );
    assert_eq!(empty.u32_at(&key(1, 0)), Err(DrawFault::UnregisteredStream));
    let input = synthetic_toml();
    let parsed = StreamRegistry::from_toml(&input, kinds()).unwrap();
    assert_eq!(parsed, registry());
    let resolved = parsed.resolve(StreamId::new(7)).unwrap();
    assert_eq!(resolved.id(), StreamId::new(7));
    assert_eq!(resolved.meaning().consumer, "rng integration tests");
    assert_eq!(resolved.entity_kind(), kinds().kind(3).unwrap());
    assert_eq!(resolved.ordinal_law(), OrdinalLawId::new(1));
    assert_eq!(resolved.card().digest(), Digest::from_bytes([0x55; 32]));
    assert_eq!(resolved.colour(), ColourTag::Unrated);
    assert_eq!(resolved.unit(), UsageUnit::Days);
    assert!(!resolved.exogenous());
    assert!(!resolved.beyond_card());
    for (from, to) in [
        ("stream32-serial48-ordinal48/v1", "truncated-layout/v1"),
        ("low32-high32/v1", "high32-low32/v1"),
        ("philox4x32-10-word0/v1", "philox4x32-10-word1/v1"),
        ("fraction_bits = 20", "fraction_bits = 19"),
        ("knots = 4097", "knots = 4096"),
        ("rounding = \"floor\"", "rounding = \"nearest\""),
        ("exclusive-unless-plateau", "inclusive"),
    ] {
        assert_eq!(
            StreamRegistry::from_toml(&input.replace(from, to), kinds()),
            Err(RegistryFault::UnsupportedProfile),
            "{from}"
        );
    }
    assert_eq!(
        StreamRegistry::from_toml(
            &input.replace("schema_version = 1", "schema_version = 2"),
            kinds()
        ),
        Err(RegistryFault::Version(2))
    );
    assert_eq!(
        StreamRegistry::from_toml(&input.replace("keyed_by = 3", "keyed_by = 250"), kinds()),
        Err(RegistryFault::UnregisteredEntityKind(250))
    );
    assert_eq!(
        StreamRegistry::from_toml(
            &input.replace("ordinal_law = 1", "ordinal_law = 2"),
            kinds()
        ),
        Err(RegistryFault::UnregisteredOrdinalLaw(OrdinalLawId::new(2)))
    );
    assert!(matches!(
        StreamRegistry::from_toml(
            &input.replace("unit = \"days\"", "unit = \"fortnights\""),
            kinds()
        ),
        Err(RegistryFault::Parse(_))
    ));
    assert!(matches!(
        StreamRegistry::from_toml(
            &input.replace("beyond_card = false", "beyond_card = false\nunknown = 1"),
            kinds()
        ),
        Err(RegistryFault::Parse(_))
    ));
    eprintln!(
        "registry_admission: exact layout, extraction, quantizer, kind, ordinal law and metadata validated"
    );
}

#[test]
fn same_labels_allow_distinct_entity_kinds_and_ordinal_laws() {
    let registry = StreamRegistry::new(
        kinds(),
        [
            (OrdinalLawId::new(1), "synthetic visit ordinal".into()),
            (OrdinalLawId::new(2), "synthetic maintenance ordinal".into()),
        ],
        [
            synthetic_keyed_stream(7, 3, 1, None),
            synthetic_keyed_stream(8, 2, 1, None),
            synthetic_keyed_stream(9, 3, 2, None),
        ],
    )
    .unwrap();
    assert_eq!(registry.streams().count(), 3);
    for (id, kind, ordinal_law) in [(7, 3, 1), (8, 2, 1), (9, 3, 2)] {
        let resolved = registry.resolve(StreamId::new(id)).unwrap();
        assert_eq!(resolved.ordinal_law(), OrdinalLawId::new(ordinal_law));
        let mut at = key(1, 0);
        at.stream = StreamId::new(id);
        at.entity = EntityKey::new_checked(kinds().kind(kind).unwrap(), 1).unwrap();
        assert_eq!(registry.pack(&at).unwrap().0, [id, 1, 0, 0]);
    }
    eprintln!("registry mappings: kind and ordinal law distinguish otherwise equal labels");
}

#[test]
fn registry_rejects_duplicate_addresses_and_semantic_mappings() {
    let law = || {
        [(
            OrdinalLawId::new(1),
            "synthetic entity visit ordinal".into(),
        )]
    };
    assert_eq!(
        StreamRegistry::new(
            kinds(),
            law(),
            [synthetic_stream(7, None), synthetic_stream(7, None)]
        ),
        Err(RegistryFault::DuplicateStream(StreamId::new(7)))
    );
    assert_eq!(
        StreamRegistry::new(
            kinds(),
            law(),
            [synthetic_stream(7, None), synthetic_stream(8, None)]
        ),
        Err(RegistryFault::DuplicateMeaning)
    );
    assert_eq!(
        StreamRegistry::new(
            kinds(),
            [
                (OrdinalLawId::new(1), "a".into()),
                (OrdinalLawId::new(1), "b".into())
            ],
            []
        ),
        Err(RegistryFault::DuplicateOrdinalLaw(OrdinalLawId::new(1)))
    );
    let input = synthetic_toml().replace("draws = \"synthetic visit duration\"", "draws = \" \"");
    assert_eq!(
        StreamRegistry::from_toml(&input, kinds()),
        Err(RegistryFault::EmptyMeaning)
    );
    eprintln!(
        "registry collisions: duplicate stream IDs, semantic mappings and ordinal laws refused"
    );
}

#[test]
fn quantile_known_answers() {
    let table = admitted(linear_values());
    assert_eq!(table.sample(0), Ok(0));
    assert_eq!(table.sample(u32::MAX), Ok(4_095_999));
    assert_eq!(table.sample((5 << 20) | (1 << 19)), Ok(5_500));
    for interval in 0..4096 {
        assert_eq!(table.sample(interval << 20), Ok(i64::from(interval) * 1000));
        assert_eq!(
            table.sample((interval << 20) | 0x000f_ffff),
            Ok(i64::from(interval) * 1000 + 999)
        );
    }
    // Independent, explicit canonical prefix pins domain, version, law, count
    // and byte order. BLAKE3 itself has known-answer coverage in digest.rs.
    let mut canonical = b"frr-int-quantiles\0\x01\0\x01\0\0\x10\x01".to_vec();
    for value in 0i64..4097 {
        canonical.extend_from_slice(&(value * 1000).to_be_bytes());
    }
    assert_eq!(table.to_bytes(), canonical);
    assert_eq!(table.content(), Digest::hash(&canonical));
    assert_eq!(admitted(linear_values()).content(), table.content());
    let mut changed = linear_values();
    changed[100] += 1;
    assert_ne!(admitted(changed).content(), table.content());
    eprintln!(
        "quantile_known_answers: 4096 interval boundaries, half-fraction, last endpoint and canonical digest"
    );
}

#[test]
fn quantile_admission_refuses_malformed_laws_knots_and_content() {
    let table = admitted(linear_values());
    let law = QuantizerId::LINEAR_4097_FLOOR;
    assert_eq!(
        IntQuantileTable::new(vec![0; 4096].into_boxed_slice(), law, table.content()),
        Err(QuantileFault::Length {
            expected: 4097,
            actual: 4096
        })
    );
    let mut descending = linear_values();
    descending[100] = 0;
    assert_eq!(
        IntQuantileTable::new(descending, law, table.content()),
        Err(QuantileFault::NonMonotone { index: 100 })
    );
    assert_eq!(
        IntQuantileTable::new(linear_values(), QuantizerId::new(2), table.content()),
        Err(QuantileFault::UnknownQuantizer(QuantizerId::new(2)))
    );
    assert!(matches!(
        IntQuantileTable::new(linear_values(), law, Digest::from_bytes([0; 32])),
        Err(QuantileFault::DigestMismatch { .. })
    ));
    let bytes = table.to_bytes();
    assert_eq!(
        IntQuantileTable::from_bytes(&bytes, table.content()),
        Ok(table.clone())
    );
    assert!(IntQuantileTable::from_bytes(&bytes[..bytes.len() - 1], table.content()).is_err());
    let mut corrupt = bytes.clone();
    corrupt.push(0);
    assert!(IntQuantileTable::from_bytes(&corrupt, table.content()).is_err());
    corrupt = bytes.clone();
    corrupt[0] ^= 1;
    assert_eq!(
        IntQuantileTable::from_bytes(&corrupt, table.content()),
        Err(QuantileFault::InvalidEncoding)
    );
    corrupt = bytes.clone();
    corrupt[20] = 2; // quantizer low byte in the fixed prefix
    assert_eq!(
        IntQuantileTable::from_bytes(&corrupt, table.content()),
        Err(QuantileFault::UnknownQuantizer(QuantizerId::new(2)))
    );
    corrupt = bytes.clone();
    corrupt[24] = 0; // 4096 declared knots, but 4097 payload knots
    assert_eq!(
        IntQuantileTable::from_bytes(&corrupt, table.content()),
        Err(QuantileFault::InvalidEncoding)
    );
    corrupt = bytes;
    *corrupt.last_mut().unwrap() ^= 1;
    assert!(matches!(
        IntQuantileTable::from_bytes(&corrupt, table.content()),
        Err(QuantileFault::DigestMismatch { .. })
    ));
    assert_eq!(
        synthetic_stream(7, Some(table.content())).check_quantiles(&table),
        Ok(())
    );
    assert_eq!(
        synthetic_stream(7, None).check_quantiles(&table),
        Err(QuantileFault::StreamTableMismatch)
    );
    assert_eq!(
        synthetic_stream(7, Some(Digest::from_bytes([0; 32]))).check_quantiles(&table),
        Err(QuantileFault::StreamTableMismatch)
    );
    eprintln!(
        "quantile admission: length, monotonicity, law, canonical encoding, digest and stream binding"
    );
}

#[test]
fn quantile_extreme_signed_endpoints_and_plateaus() {
    let mut extreme = vec![i64::MAX; 4097].into_boxed_slice();
    extreme[0] = i64::MIN;
    let table = admitted(extreme);
    assert_eq!(table.sample(0), Ok(i64::MIN));
    assert_eq!(
        table.sample(1 << 19),
        Ok(-1),
        "floor halfway across the entire signed range"
    );
    assert_eq!(table.sample(1 << 20), Ok(i64::MAX));
    assert_eq!(
        table.sample(u32::MAX),
        Ok(i64::MAX),
        "endpoint plateau remains representable"
    );
    let min = admitted(vec![i64::MIN; 4097].into_boxed_slice());
    let max = admitted(vec![i64::MAX; 4097].into_boxed_slice());
    for u in [0, 1, (1 << 19), (1 << 20) - 1, 1 << 20, u32::MAX] {
        assert_eq!(min.sample(u), Ok(i64::MIN));
        assert_eq!(max.sample(u), Ok(i64::MAX));
    }
    let shifted = admitted(
        (0i64..4097)
            .map(|i| i * 1000 - 2_000_000)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    assert_eq!(shifted.sample((5 << 20) | (1 << 19)), Ok(-1_994_500));
    let mut previous = table.sample(0).unwrap();
    for u in [
        1,
        17,
        (1 << 19) - 1,
        1 << 19,
        (1 << 20) - 1,
        1 << 20,
        u32::MAX,
    ] {
        let next = table.sample(u).unwrap();
        assert!(next >= previous);
        previous = next;
    }
    eprintln!(
        "quantile extremes: i128 products across i64 range, negative floors and plateau endpoints"
    );
}

#[test]
fn lift_header_matches_registry() {
    let registry: toml::Value =
        toml::from_str(include_str!("../../../registries/lifts.toml")).unwrap();
    let lift = registry["lift"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["lift_id"].as_str() == Some("LIFT-PHILOX-1"))
        .unwrap();
    let source = include_str!("../src/rng/philox.rs");
    let header: BTreeMap<_, _> = source
        .lines()
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.strip_prefix("// ")?.split_once(": "))
        .collect();
    for (header_key, registry_key) in [
        ("frr-lift", "lift_id"),
        ("upstream-repo", "upstream_repo"),
        ("upstream-commit", "upstream_commit"),
        ("upstream-path", "upstream_path"),
        ("upstream-sha256", "upstream_sha256"),
        ("licence", "licence"),
    ] {
        assert_eq!(header[header_key], lift[registry_key].as_str().unwrap());
    }
    assert_eq!(
        header["upstream-sha256"],
        "sha256:2cb5bbfe21d6bf5438283476ed82fd291c7461d888f5877ba221d7254c13b4e3"
    );
    assert_eq!(
        header["upstream-commit"],
        "fa79f7eb0550e5c0a3af63df5df5819113806056"
    );
    assert_eq!(header["upstream-lines"], "1-40, 110-143");
    assert!(header["modifications"].contains("arithmetic unchanged"));
    eprintln!(
        "lift_header_matches_registry: exact pinned upstream provenance; local bytes checked by xtask check-lifts"
    );
}

/// BD-0015 test 1: the three Random123 `philox4x32-10` known-answer vectors
/// exercised through the public `frr_core::rng::philox::philox4x32_10` entry point.
#[test]
fn philox_random123_kat() {
    let cases: [([u32; 4], [u32; 2], [u32; 4]); 3] = [
        (
            [0, 0, 0, 0],
            [0, 0],
            [0x6627_e8d5, 0xe169_c58d, 0xbc57_ac4c, 0x9b00_dbd8],
        ),
        (
            [0xffff_ffff; 4],
            [0xffff_ffff; 2],
            [0x408f_276d, 0x41c8_3b0e, 0xa20b_c7c6, 0x6d54_51fd],
        ),
        (
            [0x243f_6a88, 0x85a3_08d3, 0x1319_8a2e, 0x0370_7344],
            [0xa409_3822, 0x299f_31d0],
            [0xd16c_fe09, 0x94fd_cceb, 0x5001_e420, 0x2412_6ea1],
        ),
    ];
    for (idx, (ctr, key, want)) in cases.iter().enumerate() {
        let got = rng::philox::philox4x32_10(*ctr, *key);
        assert_eq!(got, *want, "Random123 KAT {idx} mismatch");
    }
    eprintln!("philox_random123_kat: all 3 Random123 vectors matched");
}

/// BD-0015 test 8: canonical big-endian byte stream covering tests 1, 3, 4 and 7
/// compared byte-for-byte against hand-pinned expected outputs across ISAs.
#[test]
fn cross_isa_bytes() {
    let registry = registry();
    let mut actual = Vec::new();
    let mut expected = Vec::new();

    // Test 1: three Random123 KAT outputs (48 bytes).
    let kats: [([u32; 4], [u32; 2], [u32; 4]); 3] = [
        (
            [0, 0, 0, 0],
            [0, 0],
            [0x6627_e8d5, 0xe169_c58d, 0xbc57_ac4c, 0x9b00_dbd8],
        ),
        (
            [0xffff_ffff; 4],
            [0xffff_ffff; 2],
            [0x408f_276d, 0x41c8_3b0e, 0xa20b_c7c6, 0x6d54_51fd],
        ),
        (
            [0x243f_6a88, 0x85a3_08d3, 0x1319_8a2e, 0x0370_7344],
            [0xa409_3822, 0x299f_31d0],
            [0xd16c_fe09, 0x94fd_cceb, 0x5001_e420, 0x2412_6ea1],
        ),
    ];
    for (ctr, k, want) in kats {
        for w in rng::philox::philox4x32_10(ctr, k) {
            actual.extend_from_slice(&w.to_be_bytes());
        }
        for w in want {
            expected.extend_from_slice(&w.to_be_bytes());
        }
    }

    // Test 3: hand-built DrawKey packing + draw_u32 + 48-bit boundary counter.
    let at = key(0x0000_abcd_1234_5678, 0x0000_00ef_0000_0009);
    let (ctr, kwords) = rng::pack(&at, &registry).unwrap();
    for w in ctr {
        actual.extend_from_slice(&w.to_be_bytes());
    }
    for w in kwords {
        actual.extend_from_slice(&w.to_be_bytes());
    }
    actual.extend_from_slice(&rng::draw_u32(&at, &registry).unwrap().to_be_bytes());
    for w in [
        7u32,
        0x1234_5678,
        0x00ef_abcd,
        9,
        0x89ab_cdef,
        0x0123_4567,
        0x7844_8b79,
    ] {
        expected.extend_from_slice(&w.to_be_bytes());
    }

    // Test 4: baseline + 16 serial high-half toggles + 16 ordinal high-half toggles.
    let serial_draws: [u32; 16] = [
        0xa8340807, 0x4922feb1, 0xbb19407c, 0x778317b5, 0x603589e3, 0x28e1fa70, 0x20d60317,
        0xd4acf238, 0xd371e999, 0xab0673a6, 0x1b38d819, 0x1fbf32c5, 0x4f202498, 0xfe69fdec,
        0xaaa1cf54, 0x3f8a548e,
    ];
    let ordinal_draws: [u32; 16] = [
        0x08118f56, 0x403a55eb, 0xe4ff7df4, 0x7237e25e, 0xbad5351b, 0x48b8a676, 0xd12a28be,
        0x8b9a91a7, 0xaf7605cf, 0x6c77f45b, 0xb8070aeb, 0x5e486d32, 0xd0b3886d, 0xe77fe136,
        0x3b76f5f7, 0x8adf7364,
    ];
    actual.extend_from_slice(
        &registry
            .draw_u32(&key(0x1234_5678, 9))
            .unwrap()
            .to_be_bytes(),
    );
    expected.extend_from_slice(&0xfd0c_865bu32.to_be_bytes());
    for bit in 0..16 {
        let s = key(0x1234_5678 | (1u64 << (32 + bit)), 9);
        let o = key(0x1234_5678, 9 | (1u64 << (32 + bit)));
        actual.extend_from_slice(&registry.draw_u32(&s).unwrap().to_be_bytes());
        actual.extend_from_slice(&registry.draw_u32(&o).unwrap().to_be_bytes());
        expected.extend_from_slice(&serial_draws[bit].to_be_bytes());
        expected.extend_from_slice(&ordinal_draws[bit].to_be_bytes());
    }

    // Test 7: linear 4097-knot quantile table canonical digest and pinned samples.
    let table = admitted(linear_values());
    actual.extend_from_slice(table.content().as_bytes());
    for (u, want) in [
        (0u32, 0i64),
        (u32::MAX, 4_095_999i64),
        ((5 << 20) | (1 << 19), 5_500i64),
    ] {
        actual.extend_from_slice(&table.sample(u).unwrap().to_be_bytes());
        expected.extend_from_slice(&want.to_be_bytes());
    }
    // Insert expected canonical table digest right before the 3 quantile samples.
    let mut canonical = b"frr-int-quantiles\0\x01\0\x01\0\0\x10\x01".to_vec();
    for value in 0i64..4097 {
        canonical.extend_from_slice(&(value * 1000).to_be_bytes());
    }
    let table_digest = Digest::hash(&canonical);
    let insert_at = expected.len() - 24;
    expected.splice(
        insert_at..insert_at,
        table_digest.as_bytes().iter().copied(),
    );

    assert_eq!(actual, expected, "cross-ISA canonical byte vector mismatch");
    let digest = Digest::hash(&actual);
    assert_eq!(digest, Digest::hash(&expected));
    eprintln!(
        "cross_isa_bytes: verified {} canonical bytes across tests 1, 3, 4 and 7 (blake3={digest})",
        actual.len()
    );
}

/// BD-0015 test 9: neither `rng.rs` nor `rng/philox.rs` uses ambient time,
/// OS entropy, floating-point types, or unordered hash collections, and
/// `frr-core` is registered at determinism class `D0`.
#[test]
fn no_ambient_inputs() {
    let strip_comments = |src: &str| -> String {
        src.lines()
            .map(|line| line.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let banned = [
        "std::time",
        "SystemTime",
        "Instant",
        "HashMap",
        "HashSet",
        "getrandom",
        "OsRng",
        "ThreadRng",
        "std::fs",
        "std::net",
        "std::env",
        "f32",
        "f64",
    ];
    for (name, raw) in [
        ("crates/frr-core/src/rng.rs", include_str!("../src/rng.rs")),
        (
            "crates/frr-core/src/rng/philox.rs",
            include_str!("../src/rng/philox.rs"),
        ),
    ] {
        let code = strip_comments(raw);
        for token in banned {
            assert!(
                !code.contains(token),
                "{name} must not contain banned nondeterminism/float token `{token}`"
            );
        }
    }
    let det_toml = include_str!("../../../registries/determinism.toml");
    assert!(
        det_toml.contains("frr-core"),
        "registries/determinism.toml must register frr-core"
    );
    eprintln!(
        "no_ambient_inputs: verified rng.rs and rng/philox.rs free of std::time, entropy, floats, I/O and hash collections"
    );
}
