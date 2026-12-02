use core::any::TypeId;
use core::marker::PhantomData;
use frr_core::{Digest, ids::*};
use serde::{Serialize, de::DeserializeOwned};
use std::collections::BTreeSet;

fn roundtrip<T: Serialize + DeserializeOwned + Eq + core::fmt::Debug>(value: T) {
    let json = serde_json::to_vec(&value).unwrap();
    let decoded: T = serde_json::from_slice(&json).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(serde_json::to_vec(&decoded).unwrap(), json);
}

#[test]
fn typed_ids_not_interchangeable() {
    // Exercise constructors and wire encoders so mut-core-ids-alias activates,
    // then verify every §27.8 typed id is a distinct nominal type (matching the
    // compile-fail + control doctests in crates/frr-core/src/ids.rs).
    let _ = WorldId::new(7).to_bytes();
    let _ = CompanyId::new(7).to_bytes();
    let _ = PrincipalId::new(7).to_bytes();
    let _ = YardId::new(7).to_bytes();
    let _ = ZoneId::new(7).to_bytes();

    assert_ne!(
        TypeId::of::<CompanyId>(),
        TypeId::of::<PrincipalId>(),
        "CompanyId and PrincipalId must be distinct nominal types, not aliases"
    );
    assert_ne!(
        TypeId::of::<YardId>(),
        TypeId::of::<ZoneId>(),
        "YardId and ZoneId must be distinct nominal types, not aliases"
    );
    assert_ne!(
        TypeId::of::<WorldId>(),
        TypeId::of::<u32>(),
        "WorldId must not alias u32"
    );
    assert_ne!(
        TypeId::of::<WorldId>(),
        TypeId::of::<u64>(),
        "WorldId must not alias u64"
    );

    let all: [TypeId; 23] = [
        TypeId::of::<u32>(),
        TypeId::of::<u64>(),
        TypeId::of::<WorldId>(),
        TypeId::of::<CompanyId>(),
        TypeId::of::<PrincipalId>(),
        TypeId::of::<DeskKindId>(),
        TypeId::of::<DpKindId>(),
        TypeId::of::<ActionKindId>(),
        TypeId::of::<ChannelId>(),
        TypeId::of::<ClockId>(),
        TypeId::of::<PredicateId>(),
        TypeId::of::<WatchId>(),
        TypeId::of::<ReportId>(),
        TypeId::of::<SubdivId>(),
        TypeId::of::<YardId>(),
        TypeId::of::<ZoneId>(),
        TypeId::of::<DistrictId>(),
        TypeId::of::<PoolId>(),
        TypeId::of::<FleetId>(),
        TypeId::of::<TerritoryId>(),
        TypeId::of::<SegmentId>(),
        TypeId::of::<LatencyModelId>(),
        TypeId::of::<ProviderLaneId>(),
    ];
    let unique: BTreeSet<TypeId> = all.into_iter().collect();
    assert_eq!(
        unique.len(),
        all.len(),
        "every typed id must be a distinct nominal type separate from raw integers"
    );
    eprintln!(
        "typed_ids_not_interchangeable: verified all 21 typed ids plus u32/u64 have 23 distinct TypeIds"
    );
}

#[test]
fn revision_shapes_cannot_mint() {
    // Safe autoref probe (zero unsafe, zero cfg): by-value impl wins when T implements
    // the trait, falling back to by-ref when it does not. The u64 controls prove both
    // probes fire when the trait is present.
    struct Probe<T>(PhantomData<T>);

    trait DefaultProbe {
        fn has_default(self) -> bool;
    }
    impl<T: Default> DefaultProbe for Probe<T> {
        fn has_default(self) -> bool {
            let _ = T::default();
            true
        }
    }
    trait NoDefaultProbe {
        fn has_default(&self) -> bool;
    }
    impl<T> NoDefaultProbe for Probe<T> {
        fn has_default(&self) -> bool {
            false
        }
    }

    trait AddProbe {
        fn has_add(self) -> bool;
    }
    impl<T: core::ops::Add<Output = T>> AddProbe for Probe<T> {
        fn has_add(self) -> bool {
            true
        }
    }
    trait NoAddProbe {
        fn has_add(&self) -> bool;
    }
    impl<T> NoAddProbe for Probe<T> {
        fn has_add(&self) -> bool {
            false
        }
    }

    assert!(
        Probe::<u64>(PhantomData).has_default(),
        "u64 control must report Default"
    );
    assert!(
        Probe::<u64>(PhantomData).has_add(),
        "u64 control must report Add"
    );
    assert!(
        !Probe::<BeliefRev>(PhantomData).has_default(),
        "BeliefRev must not implement Default (minting belongs to WP-24)"
    );
    assert!(
        !Probe::<WorldGeneration>(PhantomData).has_default(),
        "WorldGeneration must not implement Default (minting belongs to WP-24)"
    );
    assert!(
        !Probe::<BeliefRev>(PhantomData).has_add(),
        "BeliefRev must not implement Add"
    );
    assert!(
        !Probe::<WorldGeneration>(PhantomData).has_add(),
        "WorldGeneration must not implement Add"
    );
    eprintln!(
        "revision_shapes_cannot_mint: u64 controls detected Default and Add; BeliefRev and WorldGeneration implement neither"
    );
}

#[test]
fn content_refs_distinct() {
    assert_ne!(
        TypeId::of::<ClaimRef>(),
        TypeId::of::<EvidenceCutId>(),
        "ClaimRef and EvidenceCutId must be distinct nominal types"
    );
    assert_ne!(
        TypeId::of::<SnapshotRef>(),
        TypeId::of::<AnchorRef>(),
        "SnapshotRef and AnchorRef must be distinct nominal types"
    );
    assert_ne!(
        TypeId::of::<CellCommitRef>(),
        TypeId::of::<CellId>(),
        "CellCommitRef and CellId must be distinct nominal types"
    );
    let all: [TypeId; 19] = [
        TypeId::of::<Digest>(),
        TypeId::of::<IdemKey>(),
        TypeId::of::<KeyId>(),
        TypeId::of::<EstimatorDigest>(),
        TypeId::of::<CardRef>(),
        TypeId::of::<ClaimId>(),
        TypeId::of::<ClaimRef>(),
        TypeId::of::<EvidenceCutId>(),
        TypeId::of::<ScenarioEpochId>(),
        TypeId::of::<UnitRef>(),
        TypeId::of::<SnapshotRef>(),
        TypeId::of::<AnchorRef>(),
        TypeId::of::<CellId>(),
        TypeId::of::<CellCommitRef>(),
        TypeId::of::<ArtifactDigest>(),
        TypeId::of::<BriefRef>(),
        TypeId::of::<FinalObsContractRef>(),
        TypeId::of::<RulePackDigest>(),
        TypeId::of::<ActorObjectRef>(),
    ];
    let unique: BTreeSet<TypeId> = all.into_iter().collect();
    assert_eq!(
        unique.len(),
        all.len(),
        "every content-address reference must be a distinct nominal type separate from Digest"
    );
    eprintln!(
        "content_refs_distinct: verified all 18 content-address references plus Digest have 19 distinct TypeIds"
    );
}

#[test]
fn kind_checked_decode() {
    assert_eq!(CompanyId::new(7).to_bytes(), [2, 0, 0, 0, 7]);
    assert_eq!(
        CompanyId::from_bytes(&[2, 0, 0, 0, 7]).unwrap(),
        CompanyId::new(7)
    );
    assert_eq!(
        PrincipalId::from_bytes(&[2, 0, 0, 0, 7]),
        Err(IdError::WrongKind {
            expected: 3,
            actual: 2
        })
    );
    assert!(matches!(
        CompanyId::from_bytes(&[2, 0, 0, 7]),
        Err(IdError::Length { .. })
    ));
    assert!(CompanyId::from_bytes(&[2, 0, 0, 0, 7, 0]).is_err());
    assert_eq!(
        serde_json::to_string(&CompanyId::new(7)).unwrap(),
        "\"0200000007\""
    );
    assert!(serde_json::from_str::<PrincipalId>("\"0200000007\"").is_err());
    assert!(serde_json::from_str::<CompanyId>("7").is_err());
    assert!(serde_json::from_str::<CompanyId>("\"02FFFFFFFF\"").is_err());

    macro_rules! check_ids {
        ($($name:ident = $tag:literal),+ $(,)?) => {$(
            let value = $name::new(u32::MAX);
            assert_eq!(value.get(), u32::MAX);
            assert_eq!(value.to_bytes(), [$tag, 255, 255, 255, 255]);
            assert_eq!($name::from_bytes(&value.to_bytes()).unwrap(), value);
            roundtrip(value);
        )+};
    }
    check_ids!(
        CompanyId = 2,
        PrincipalId = 3,
        DeskKindId = 4,
        DpKindId = 5,
        ActionKindId = 6,
        ChannelId = 7,
        ClockId = 8,
        PredicateId = 9,
        WatchId = 10,
        ReportId = 11,
        SubdivId = 12,
        YardId = 13,
        ZoneId = 14,
        DistrictId = 15,
        PoolId = 16,
        FleetId = 17,
        TerritoryId = 18,
        SegmentId = 19,
        LatencyModelId = 20,
        ProviderLaneId = 21
    );
    let world = WorldId::new(u64::MAX);
    assert_eq!(
        world.to_bytes(),
        [1, 255, 255, 255, 255, 255, 255, 255, 255]
    );
    assert_eq!(WorldId::from_bytes(&world.to_bytes()).unwrap(), world);
    roundtrip(world);
    eprintln!(
        "kind_checked_decode: every integer id checked against its v1 tag and width; cross-kind, numeric JSON, uppercase, truncated and trailing-byte inputs refused"
    );
}

#[test]
fn desk_id_roundtrip_and_order() {
    // These byte vectors come directly from the declared tag/width table.
    let cases: [(DeskId, &[u8]); 12] = [
        (DeskId::Dispatch(SubdivId::new(7)), &[0, 12, 0, 0, 0, 7]),
        (DeskId::Yard(YardId::new(7)), &[1, 13, 0, 0, 0, 7]),
        (DeskId::Local(ZoneId::new(7)), &[2, 14, 0, 0, 0, 7]),
        (DeskId::Crew(DistrictId::new(7)), &[3, 15, 0, 0, 0, 7]),
        (DeskId::Power(PoolId::new(7)), &[4, 16, 0, 0, 0, 7]),
        (DeskId::Car(FleetId::new(7)), &[5, 17, 0, 0, 0, 7]),
        (DeskId::OpPlan, &[6]),
        (
            DeskId::Maintenance(TerritoryId::new(7)),
            &[7, 18, 0, 0, 0, 7],
        ),
        (DeskId::Commercial(SegmentId::new(7)), &[8, 19, 0, 0, 0, 7]),
        (DeskId::Capital, &[9]),
        (DeskId::Treasury, &[10]),
        (DeskId::Strategy, &[11]),
    ];
    for (value, expected) in cases {
        assert_eq!(value.to_bytes(), expected);
        assert_eq!(DeskId::from_bytes(expected).unwrap(), value);
        roundtrip(value);
    }
    for pair in cases.windows(2) {
        assert!(pair[0].0 < pair[1].0, "DeskId declaration order changed");
        assert!(
            pair[0].0.to_bytes() < pair[1].0.to_bytes(),
            "DeskId wire order changed"
        );
    }
    assert!(DeskId::Crew(DistrictId::new(255)) < DeskId::Crew(DistrictId::new(256)));
    assert!(
        DeskId::Crew(DistrictId::new(255)).to_bytes()
            < DeskId::Crew(DistrictId::new(256)).to_bytes()
    );
    assert!(
        DeskId::from_bytes(&[3, 16, 0, 0, 0, 7]).is_err(),
        "Crew must not decode a PoolId"
    );
    assert!(DeskId::from_bytes(&[6, 0]).is_err());
    assert!(DeskId::from_bytes(&[12]).is_err());
    assert!(DeskId::from_bytes(&[]).is_err());
    eprintln!(
        "desk_id_roundtrip_and_order: all 12 variants and their independent golden bytes; Crew precedes Power; nested kind tag checked"
    );
}

#[test]
fn access_class_and_principal_ref() {
    let classes = [
        AccessClass::Actor(PrincipalId::new(7)),
        AccessClass::Actor(PrincipalId::new(8)),
        AccessClass::CriticOnly,
        AccessClass::TrainerOnly,
        AccessClass::EvaluationOnly,
    ];
    let goldens: [&[u8]; 5] = [&[0, 3, 0, 0, 0, 7], &[0, 3, 0, 0, 0, 8], &[1], &[2], &[3]];
    for (class, golden) in classes.into_iter().zip(goldens) {
        assert_eq!(class.to_bytes(), golden);
        assert_eq!(AccessClass::from_bytes(golden).unwrap(), class);
        roundtrip(class);
    }
    for (i, class) in classes.iter().enumerate() {
        for other in &classes[i + 1..] {
            assert_ne!(class, other);
            assert_ne!(class.to_bytes(), other.to_bytes());
        }
    }
    let principal = PrincipalRef {
        id: PrincipalId::new(7),
        kind: PrincipalKind::Heuristic,
        registry_head: Digest::from_bytes([0xab; 32]),
    };
    let other = PrincipalRef {
        registry_head: Digest::from_bytes([0xcd; 32]),
        ..principal
    };
    let mut golden = vec![3, 0, 0, 0, 7, 4];
    golden.extend_from_slice(&[0xab; 32]);
    assert_eq!(principal.to_bytes().as_slice(), golden);
    assert_eq!(PrincipalRef::from_bytes(&golden).unwrap(), principal);
    assert_ne!(principal, other);
    assert_ne!(principal.to_bytes(), other.to_bytes());
    assert_ne!(
        principal.to_bytes(),
        PrincipalRef {
            id: PrincipalId::new(8),
            ..principal
        }
        .to_bytes()
    );
    assert_ne!(
        principal.to_bytes(),
        PrincipalRef {
            kind: PrincipalKind::Foil,
            ..principal
        }
        .to_bytes()
    );
    roundtrip(principal);
    roundtrip(other);
    assert!(AccessClass::from_bytes(&[0, 2, 0, 0, 0, 7]).is_err());
    assert!(AccessClass::from_bytes(&[1, 0]).is_err());
    assert!(AccessClass::from_bytes(&[4]).is_err());
    assert!(AccessClass::from_bytes(&[]).is_err());
    let mut bad_principal = golden;
    bad_principal[5] = 7;
    assert!(PrincipalRef::from_bytes(&bad_principal).is_err());
    eprintln!(
        "access_class_and_principal_ref: actor scope, access classes, principal kind and registry head remain distinct on the wire"
    );
}

#[test]
fn schema_id_grammar() {
    let schema: SchemaId = "crew.call/1".parse().unwrap();
    assert_eq!(schema.name(), "crew.call");
    assert_eq!(schema.version(), 1);
    assert_eq!(schema.to_string(), "crew.call/1");
    assert_eq!(schema.to_bytes(), b"\0\0\0\0\0\0\0\tcrew.call\0\0\0\x01");
    assert_eq!(SchemaId::from_bytes(&schema.to_bytes()).unwrap(), schema);
    assert_eq!(serde_json::to_string(&schema).unwrap(), "\"crew.call/1\"");
    roundtrip(schema);
    for bad in [
        "crew.call",
        "crew.call/0",
        "Crew.Call/1",
        "crew.call/01",
        "crew.call/+1",
        "crew.call/1/2",
        "crew..call/1",
        "crew.call./1",
        ".crew/1",
        "/1",
        "crew.call/4294967296",
        "crew.call/1\n",
        "crew.call/１",
    ] {
        assert!(
            bad.parse::<SchemaId>().is_err(),
            "noncanonical schema accepted: {bad:?}"
        );
        assert!(serde_json::from_str::<SchemaId>(&serde_json::to_string(bad).unwrap()).is_err());
    }
    assert!(SchemaId::new("crew.call", 0).is_err());
    assert!(SchemaId::new("", 1).is_err());
    let field = FieldPath("payload.crew".into());
    assert_eq!(field.to_bytes(), b"\0\0\0\0\0\0\0\x0cpayload.crew");
    assert_eq!(FieldPath::from_bytes(&field.to_bytes()).unwrap(), field);
    roundtrip(field);
    assert!(FieldPath::from_bytes(&[255; 8]).is_err());
    assert!(FieldPath::from_bytes(&[0, 0, 0, 0, 0, 0, 0, 1, 255]).is_err());
    assert!(
        FieldPath::from_bytes(&[0; 9]).is_err(),
        "trailing bytes rejected"
    );
    eprintln!(
        "schema_id_grammar: canonical schema spelling, positive revision and exact length-prefixed UTF-8 fields checked"
    );
}

#[test]
fn idem_key_and_signature() {
    let key = IdemKey::from_digest(Digest::from_bytes([0xab; 32]));
    assert_eq!(key.to_bytes(), [0xab; 32]);
    assert_eq!(IdemKey::from_bytes(&[0xab; 32]).unwrap(), key);
    roundtrip(key);
    let signature = Signature {
        key: KeyId::from_digest(Digest::from_bytes([0x11; 32])),
        alg: SigAlg(1),
        bytes: vec![0xaa, 0xbb],
    };
    let mut golden = vec![0x11; 32];
    golden.extend_from_slice(&[0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0xaa, 0xbb]);
    assert_eq!(signature.to_bytes(), golden);
    assert_eq!(Signature::from_bytes(&golden).unwrap(), signature);
    for other in [
        Signature {
            key: KeyId::from_digest(Digest::from_bytes([0x22; 32])),
            ..signature.clone()
        },
        Signature {
            alg: SigAlg(2),
            ..signature.clone()
        },
        Signature {
            bytes: vec![0xaa, 0xbc],
            ..signature.clone()
        },
        Signature {
            bytes: vec![0xaa],
            ..signature.clone()
        },
    ] {
        assert_ne!(other, signature);
        assert_ne!(other.to_bytes(), signature.to_bytes());
        assert_eq!(Signature::from_bytes(&other.to_bytes()).unwrap(), other);
        roundtrip(other);
    }
    roundtrip(signature);
    assert!(Signature::from_bytes(&golden[..golden.len() - 1]).is_err());
    golden.push(0);
    assert!(Signature::from_bytes(&golden).is_err());
    golden[34..42].fill(255);
    assert!(
        Signature::from_bytes(&golden).is_err(),
        "host-size/length overflow refused before allocation"
    );
    eprintln!(
        "idem_key_and_signature: key address, algorithm id, length and every signature byte bound into canonical encoding"
    );
}

#[test]
fn token_budget_and_card_ref() {
    let budget = TokenBudget {
        max_tokens: 4096,
        estimator: EstimatorDigest::from_digest(Digest::from_bytes([0xab; 32])),
    };
    let mut golden = vec![0, 0, 16, 0];
    golden.extend_from_slice(&[0xab; 32]);
    assert_eq!(budget.to_bytes().as_slice(), golden);
    assert_eq!(TokenBudget::from_bytes(&golden).unwrap(), budget);
    assert_ne!(
        budget.to_bytes(),
        TokenBudget {
            max_tokens: 4095,
            ..budget
        }
        .to_bytes()
    );
    assert_ne!(
        budget.to_bytes(),
        TokenBudget {
            estimator: EstimatorDigest::from_digest(Digest::from_bytes([0; 32])),
            ..budget
        }
        .to_bytes()
    );
    roundtrip(budget);
    let card = CardRef::from_digest(Digest::from_bytes([0xcd; 32]));
    assert_eq!(card.to_bytes(), [0xcd; 32]);
    assert_eq!(CardRef::from_bytes(&[0xcd; 32]).unwrap(), card);
    roundtrip(card);
    eprintln!(
        "token_budget_and_card_ref: exact budget, estimator and card content addresses round-trip"
    );
}

#[test]
fn content_references_roundtrip() {
    macro_rules! check_refs {
        ($($name:ident),+ $(,)?) => {$(
            let digest = Digest::from_bytes([0xab; 32]);
            let value = $name::from_digest(digest);
            assert_eq!(value.digest(), digest);
            assert_eq!(value.to_bytes(), [0xab; 32]);
            assert_eq!($name::from_bytes(&[0xab; 32]).unwrap(), value);
            assert!($name::from_bytes(&[0xab; 31]).is_err());
            assert!($name::from_bytes(&[0xab; 33]).is_err());
            assert_eq!(serde_json::to_string(&value).unwrap(), format!("\"{}\"", "ab".repeat(32)));
            assert!(serde_json::from_str::<$name>(&format!("\"{}\"", "AB".repeat(32))).is_err());
            roundtrip(value);
        )+};
    }
    check_refs!(
        IdemKey,
        KeyId,
        EstimatorDigest,
        CardRef,
        ClaimId,
        ClaimRef,
        EvidenceCutId,
        ScenarioEpochId,
        UnitRef,
        SnapshotRef,
        AnchorRef,
        CellId,
        CellCommitRef,
        ArtifactDigest,
        BriefRef,
        FinalObsContractRef,
        RulePackDigest,
        ActorObjectRef
    );
    let id = ClaimId::from_digest(Digest::from_bytes([7; 32]));
    assert_eq!(ClaimRef::new(id).claim_id(), id);
    eprintln!(
        "content_references_roundtrip: every declared digest reference preserves all 32 bytes and canonical lowercase text"
    );
}

#[test]
fn mode_target_roundtrip_and_order() {
    let modes = [
        Mode::Sim,
        Mode::Replay,
        Mode::Shadow,
        Mode::Recommend,
        Mode::Delegated,
    ];
    for (value, tag) in modes.into_iter().zip(0_u8..5) {
        assert_eq!(value.to_bytes(), [tag]);
        assert_eq!(Mode::from_bytes(&[tag]).unwrap(), value);
        roundtrip(value);
    }
    assert!(modes.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(
        modes
            .windows(2)
            .all(|pair| pair[0].to_bytes() < pair[1].to_bytes())
    );
    assert_eq!(Target::Sandbox.to_bytes(), [0]);
    assert_eq!(Target::Real.to_bytes(), [1]);
    assert!(Target::Sandbox < Target::Real);
    for target in [Target::Sandbox, Target::Real] {
        assert_eq!(Target::from_bytes(&target.to_bytes()).unwrap(), target);
        roundtrip(target);
    }
    assert!(Mode::from_bytes(&[5]).is_err());
    assert!(Mode::from_bytes(&[0, 0]).is_err());
    assert!(Target::from_bytes(&[2]).is_err());
    assert!(Target::from_bytes(&[]).is_err());
    eprintln!(
        "mode_target_roundtrip_and_order: the five policy modes and two target tags retain declaration order"
    );
}

#[test]
fn principal_kinds_revisions_and_pins() {
    for (kind, tag) in [
        PrincipalKind::Llm,
        PrincipalKind::Rl,
        PrincipalKind::Or,
        PrincipalKind::Human,
        PrincipalKind::Heuristic,
        PrincipalKind::Foil,
        PrincipalKind::Hybrid,
    ]
    .into_iter()
    .zip(0_u8..7)
    {
        assert_eq!(kind.to_bytes(), [tag]);
        assert_eq!(PrincipalKind::from_bytes(&[tag]).unwrap(), kind);
        roundtrip(kind);
    }
    assert_eq!(Pin::Strong.to_bytes(), [0]);
    assert_eq!(Pin::Weak.to_bytes(), [1]);
    for pin in [Pin::Strong, Pin::Weak] {
        assert_eq!(Pin::from_bytes(&pin.to_bytes()).unwrap(), pin);
        roundtrip(pin);
    }
    assert!(Pin::from_bytes(&[2]).is_err());
    for number in [0, 1, 1 << 53, u64::MAX] {
        let generation = WorldGeneration(number);
        let revision = BeliefRev(number);
        assert_eq!(
            WorldGeneration::from_bytes(&number.to_be_bytes()).unwrap(),
            generation
        );
        assert_eq!(
            BeliefRev::from_bytes(&number.to_be_bytes()).unwrap(),
            revision
        );
        roundtrip(generation);
        roundtrip(revision);
    }
    assert_eq!(
        serde_json::to_string(&WorldGeneration(u64::MAX)).unwrap(),
        "\"ffffffffffffffff\""
    );
    assert_eq!(
        serde_json::to_string(&BeliefRev(0)).unwrap(),
        "\"0000000000000000\""
    );
    assert!(serde_json::from_str::<BeliefRev>("0").is_err());
    assert!(serde_json::from_str::<WorldGeneration>("\"FFFFFFFFFFFFFFFF\"").is_err());
    assert!(BeliefRev::from_bytes(&[0; 7]).is_err());
    assert!(WorldGeneration::from_bytes(&[0; 9]).is_err());
    eprintln!(
        "principal_kinds_revisions_and_pins: exact enum tags and 64-bit revision/generation values, including JSON precision boundaries, checked"
    );
}

#[test]
fn canonical_bytes_isa_stable() {
    // Hand-written big-endian bytes exercise more than a single low byte, so
    // native-endian encoding fails on a little-endian reference host.
    assert_eq!(
        WorldId::new(0x0102_0304_0506_0708).to_bytes(),
        [1, 1, 2, 3, 4, 5, 6, 7, 8]
    );
    assert_eq!(CompanyId::new(0x0102_0304).to_bytes(), [2, 1, 2, 3, 4]);
    assert_eq!(
        WorldGeneration(0x0102_0304_0506_0708).to_bytes(),
        [1, 2, 3, 4, 5, 6, 7, 8]
    );
    assert_eq!(
        BeliefRev(0x0102_0304_0506_0708).to_bytes(),
        [1, 2, 3, 4, 5, 6, 7, 8]
    );
    assert_eq!(SigAlg(0x1234).to_bytes(), [0x12, 0x34]);
    assert_eq!(SigAlg::from_bytes(&[0x12, 0x34]).unwrap(), SigAlg(0x1234));
    let schema = SchemaId::new("crew.call", 0x0102_0304).unwrap();
    assert_eq!(
        schema.to_bytes(),
        b"\0\0\0\0\0\0\0\tcrew.call\x01\x02\x03\x04"
    );
    // Representative fixtures from tests 3, 5, 6, 7 and 9 pinned to big-endian goldens.
    assert_eq!(
        DeskId::Crew(DistrictId::new(7)).to_bytes(),
        [3, 15, 0, 0, 0, 7]
    );
    assert_eq!(
        AccessClass::Actor(PrincipalId::new(7)).to_bytes(),
        [0, 3, 0, 0, 0, 7]
    );
    let mut principal_golden = vec![3, 0, 0, 0, 7, 4];
    principal_golden.extend_from_slice(&[0xab; 32]);
    assert_eq!(
        PrincipalRef {
            id: PrincipalId::new(7),
            kind: PrincipalKind::Heuristic,
            registry_head: Digest::from_bytes([0xab; 32]),
        }
        .to_bytes()
        .as_slice(),
        principal_golden
    );
    assert_eq!(
        FieldPath("payload.crew".into()).to_bytes(),
        b"\0\0\0\0\0\0\0\x0cpayload.crew"
    );
    assert_eq!(
        IdemKey::from_digest(Digest::from_bytes([0xab; 32])).to_bytes(),
        [0xab; 32]
    );
    let mut sig_golden = vec![0x11; 32];
    sig_golden.extend_from_slice(&[0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0xaa, 0xbb]);
    assert_eq!(
        Signature {
            key: KeyId::from_digest(Digest::from_bytes([0x11; 32])),
            alg: SigAlg(1),
            bytes: vec![0xaa, 0xbb],
        }
        .to_bytes(),
        sig_golden
    );
    let mut budget_golden = vec![0, 0, 16, 0];
    budget_golden.extend_from_slice(&[0xab; 32]);
    assert_eq!(
        TokenBudget {
            max_tokens: 4096,
            estimator: EstimatorDigest::from_digest(Digest::from_bytes([0xab; 32])),
        }
        .to_bytes()
        .as_slice(),
        budget_golden
    );
    assert_eq!(
        CardRef::from_digest(Digest::from_bytes([0xcd; 32])).to_bytes(),
        [0xcd; 32]
    );
    eprintln!(
        "canonical_bytes_isa_stable: fixed v1 byte contract checked on the executing host across tests 3, 5, 6, 7 and 9 fixtures; cross-ISA qualification requires both CI lanes"
    );
}
