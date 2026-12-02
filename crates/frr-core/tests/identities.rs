use frr_core::{Blake3, key::*};
use serde::{Serialize, de::DeserializeOwned};

fn roundtrip<T: Serialize + DeserializeOwned + PartialEq + core::fmt::Debug>(value: T) {
    let bytes = serde_json::to_vec(&value).unwrap();
    let restored: T = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(restored, value);
    assert_eq!(serde_json::to_vec(&restored).unwrap(), bytes);
}

#[test]
fn entity_key_pack_roundtrip() {
    let registry = EntityKindRegistry::built_in().unwrap();
    let kind = registry.kind(3).unwrap();
    let key = EntityKey::new_checked(kind, (1 << 48) - 1).unwrap();
    assert_eq!(key.raw(), 0x0300_ffff_ffff_ffff);
    assert_eq!(key.to_bytes(), [3, 0, 255, 255, 255, 255, 255, 255]);
    assert_eq!(
        EntityKey::from_bytes(&key.to_bytes(), registry).unwrap(),
        key
    );
    assert_eq!(key.kind(), kind);
    assert_eq!(key.serial(), (1 << 48) - 1);
    assert_eq!(serde_json::to_string(&key).unwrap(), "\"0300ffffffffffff\"");
    roundtrip(key);
    assert!(matches!(
        EntityKey::new_checked(kind, 1 << 48),
        Err(KeyError::SerialOutOfRange(_))
    ));
    assert!(matches!(
        EntityKey::from_raw(0x0301_0000_0000_0000, registry),
        Err(KeyError::ReservedBits(1))
    ));
    assert!(matches!(
        EntityKey::from_raw(0xff00_0000_0000_0000, registry),
        Err(KeyError::UnknownKind(255))
    ));
    assert!(serde_json::from_str::<EntityKey>("\"0300FFFFFFFFFFFF\"").is_err());
    assert!(serde_json::from_str::<EntityKey>("\"0301000000000000\"").is_err());
    assert!(EntityKey::from_bytes(&[0; 7], registry).is_err());
    eprintln!(
        "entity_key_pack_roundtrip: 48-bit serial, zero reserved byte, registered kind and fixed golden checked"
    );
}

struct Car;
impl EntityType for Car {
    const KIND: u8 = 3;
}
struct Train;
impl EntityType for Train {
    const KIND: u8 = 2;
}

#[test]
fn entity_id_generation() {
    let registry = EntityKindRegistry::built_in().unwrap();
    let car = EntityId::<Car>::new_checked(17, 9, registry).unwrap();
    assert_eq!(car.to_bytes(), [3, 0, 0, 0, 17, 0, 0, 0, 9]);
    assert_eq!(
        EntityId::<Car>::from_bytes(&car.to_bytes(), registry).unwrap(),
        car
    );
    assert!(matches!(
        EntityId::<Train>::from_bytes(&car.to_bytes(), registry),
        Err(KeyError::WrongKind {
            expected: 2,
            actual: 3
        })
    ));
    assert!(car.validate_generation(9).is_ok());
    assert!(matches!(
        car.validate_generation(10),
        Err(KeyError::StaleGeneration {
            handle: 9,
            live: 10
        })
    ));
    assert_eq!(car.next_generation(), Some(10));
    let retiring = EntityId::<Car>::new_checked(17, u32::MAX, registry).unwrap();
    assert_eq!(
        retiring.next_generation(),
        None,
        "the allocator must retire this slot, never wrap to 0"
    );
    roundtrip(car);
    eprintln!(
        "entity_id_generation: cross-kind decode, stale generation and wrap retirement checked"
    );
}

#[test]
fn kind_registry_load() {
    let registry = EntityKindRegistry::built_in().unwrap();
    assert!(registry.records().any(|r| r.name == "Intervention"));
    assert!(registry.records().any(|r| r.name == "Cut"));
    assert_eq!(registry.record(7).unwrap().name, "Locomotive");
    assert_eq!(registry.kind(255), Err(KeyError::UnknownKind(255)));
    assert!(matches!(
        EntityKindRegistry::from_toml(&format!(
            "{ENTITY_KINDS_TOML}\n[[kind]]\ncode=3\nname='Other'\nowner_section='15'\n"
        )),
        Err(KeyError::DuplicateKindCode(3))
    ));
    assert!(matches!(
        EntityKindRegistry::from_toml(&format!(
            "{ENTITY_KINDS_TOML}\n[[kind]]\ncode=255\nname='Car'\nowner_section='15'\n"
        )),
        Err(KeyError::DuplicateKindName(_))
    ));
    assert!(EntityKindRegistry::from_toml("schema_version=2\nkind=[]").is_err());
    assert!(EntityKindRegistry::from_toml("schema_version=1\nkind=[]").is_err());
    assert!(serde_json::from_str::<EntityKind>("255").is_err());
    eprintln!(
        "kind_registry_load: duplicate code/name, unknown kind, empty registry and schema version refused"
    );
}

#[test]
fn stable_identity_retains_all_serial_bits_across_slot_reuse() {
    let registry = EntityKindRegistry::built_in().unwrap();
    let kind = registry.kind(3).unwrap();
    let first = EntityKey::new_checked(kind, 7).unwrap();
    let later = EntityKey::new_checked(kind, (1 << 32) + 7).unwrap();
    assert_ne!(
        first, later,
        "a stable serial must never truncate into a 32-bit arena index"
    );
    assert!(first < later);
    let old_slot = EntityId::<Car>::new_checked(7, 0, registry).unwrap();
    let moved = EntityId::<Car>::new_checked(99, 5, registry).unwrap();
    let reused = EntityId::<Car>::new_checked(7, 1, registry).unwrap();
    assert_ne!(old_slot, moved);
    assert_ne!(old_slot, reused);
    // The stable key is serialized on its own, not reconstructed from any slot.
    assert_eq!(
        EntityKey::from_bytes(&first.to_bytes(), registry).unwrap(),
        first
    );
    assert_eq!(
        EntityKey::from_bytes(&later.to_bytes(), registry).unwrap(),
        later
    );
}

#[test]
fn refusal_basis_field_shapes() {
    let snapshot = SnapshotId(Sha256([0xab; 32]));
    assert_eq!(
        serde_json::to_string(&snapshot).unwrap(),
        format!("\"{}\"", "ab".repeat(32))
    );
    roundtrip(snapshot);
    roundtrip(PolicyRevision {
        policy: Blake3::from_bytes([1; 32]),
        revision: 3,
    });
    assert!(serde_json::from_str::<SnapshotId>(&format!("\"{}\"", "AB".repeat(32))).is_err());
    assert!(
        serde_json::from_str::<PolicyRevision>(&format!(
            "{{\"policy\":\"{}\",\"revision\":3,\"extra\":true}}",
            "01".repeat(32)
        ))
        .is_err()
    );
}

#[test]
fn shared_reference_shapes() {
    macro_rules! check_integer_keys {
        ($($name:ident),+ $(,)?) => {$(
            let value = $name::new_checked(7);
            assert_eq!($name::from_bytes(&value.to_bytes()).unwrap(), value);
            roundtrip(value);
        )+};
    }
    check_integer_keys! {
        UnitId, SegId, GrantId, RailroadId, InterchangeId, HandoffLineageId, HandoffAttemptId,
        ShipmentId, ShipperSiteId, ChargeId, SettlementId, PartyId, QuoteId, RfqId, AfeId,
        DecisionId, AltId, WorkAttemptId, CompletedWorkId, AssetId, InstallationId, RenewalNeedId,
        FirmId, CompartmentId, DialectId, LawVersionId, ScenarioId, ExposureKindId, CovariateId, BinId, VariantId,
    }
    assert_eq!(InterchangeId::new_checked(7).to_bytes(), [0, 0, 0, 7]);
    assert_eq!(ExposureKindId::new_checked(7).to_bytes(), [0, 7]);
    assert_eq!(
        ShipmentId::new_checked(7).to_bytes(),
        [0, 0, 0, 0, 0, 0, 0, 7]
    );
    let digest = Blake3::from_bytes([0xab; 32]);
    macro_rules! check_digest_refs {
        ($($name:ident),+ $(,)?) => {$(
            let value = $name::new_checked(digest);
            assert_eq!(value.to_bytes(), [0xab; 32]);
            assert_eq!($name::from_bytes(&value.to_bytes()).unwrap(), value);
            assert_eq!(serde_json::to_string(&value).unwrap(), format!("\"{}\"", "ab".repeat(32)));
            roundtrip(value);
        )+};
    }
    check_digest_refs! {
        ClearingRef, QuoteRef, ContractRef, TariffItemRef, ScheduleRef, LeaseRef, FacilityRef,
        CapitalProjectRef, ChargeComponentRef, MaintainerRef, MaintenanceProgramRef, MowScheduleRef,
        WorkScopeRef, LegalCiteRef, PairedRunRef, FlowPerimeterRef, TerminalValueReceiptRef,
        TerminalReferenceReceiptRef, ObligationRef, HandoverPolicyRef, DisposalMarketRef,
        QualificationProgramRef, FxReceiptRef, DelayVolumeFitRef, ScenarioSetDigest,
        ExecutionReceiptRef, EvidenceArtifactRef, BuildDigest, SnapshotDigest,
    }
    roundtrip(DecisionCardRef {
        id: DecisionId::new_checked(7),
        digest,
    });
    for gate in ["GATE-KERN-1", "KILL-ARCHIVE-1", "GATE-KERN-1 v2"] {
        roundtrip(GateId::new_checked(gate).unwrap());
    }
    for bad in [
        "gate-kern-1",
        "GATE-",
        "GATE--1",
        "GATE-KERN-1 v0",
        "GATE-KERN-1 v01",
        "GATE-KERN-1 v2\n",
    ] {
        assert!(GateId::new_checked(bad).is_err(), "invalid gate: {bad:?}");
        assert!(serde_json::from_str::<GateId>(&serde_json::to_string(bad).unwrap()).is_err());
    }
    roundtrip(FallbackId::new_checked("analytical-mxn").unwrap());
    for bad in ["Analytical MXN", "analytical--mxn", "-mxn", "mxn-", ""] {
        assert!(
            FallbackId::new_checked(bad).is_err(),
            "invalid fallback: {bad:?}"
        );
        assert!(
            serde_json::from_str::<FallbackId>(&serde_json::to_string(bad).unwrap()).is_err(),
            "decoded invalid fallback: {bad:?}"
        );
    }
    roundtrip(TruthFamilyId::new_checked("gen:shortline/v1").unwrap());
    assert!(TruthFamilyId::new_checked("gen:shortline/v1\n").is_err());
    eprintln!(
        "shared_reference_shapes: every declared shared key/reference round-tripped; fixed integer/hash bytes checked"
    );
}
