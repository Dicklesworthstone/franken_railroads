//! BD-0013.3 (`frr-877.2.3`) §32.4 clock witness and §6.3 `RecordStamp` tests.
//!
//! All expected numeric bounds, wire encodings, and registry revisions are hand-pinned
//! literals computed independently of the production code.

mod witness {
    use frr_core::{
        Digest,
        ids::{AnchorRef, CellCommitRef, CellId},
        time::{
            ConversionPolicy, ScenarioEpoch, SmearFunctionId, Tick, TimeScale, UtcMillis,
            witness::{
                CLOCK_WITNESSES_TOML, ClockEvidence, ClockReading, ClockSource, ClockWitness,
                ClockWitnessId, ClockWitnessRegistry, CommitAnchor, CutoffPrecedence,
                DisabledHostClock, ExternalTimestampToken, HostRealtimeSample, ReadingStatus,
                RecordStamp, SyncEvidence, SyncPolicyRef, TimestampAuthorityRef, TokenEvidence,
                WitnessError,
            },
        },
    };
    use serde::{Serialize, de::DeserializeOwned};

    fn roundtrip_json<T: Serialize + DeserializeOwned + Eq + core::fmt::Debug>(value: &T) {
        let json = serde_json::to_vec(value).expect("serialize json");
        let decoded: T = serde_json::from_slice(&json).expect("deserialize json");
        assert_eq!(&decoded, value);
        assert_eq!(serde_json::to_vec(&decoded).expect("re-serialize"), json);
    }

    fn sample_commit() -> CommitAnchor {
        CommitAnchor::new(
            CellId::from_digest(Digest::from_bytes([0x11; 32])),
            CellCommitRef::from_digest(Digest::from_bytes([0x22; 32])),
            42,
        )
    }

    fn host_witness(precision_ms: u32, uncertainty_bound_ms: u32) -> ClockWitness {
        ClockWitness::new(
            "host-test-v1".parse().unwrap(),
            ClockSource::HostRealtime {
                sync_policy: SyncPolicyRef::from_digest(Digest::from_bytes([0xaa; 32])),
            },
            TimeScale::PosixMs,
            ConversionPolicy::RefuseLeapLabels,
            precision_ms,
            uncertainty_bound_ms,
        )
        .expect("valid host witness")
    }

    fn external_witness(
        authority: TimestampAuthorityRef,
        precision_ms: u32,
        uncertainty_bound_ms: u32,
    ) -> ClockWitness {
        ClockWitness::new(
            "tsa-test-v1".parse().unwrap(),
            ClockSource::ExternalTimestamp { authority },
            TimeScale::Utc,
            ConversionPolicy::RefuseLeapLabels,
            precision_ms,
            uncertainty_bound_ms,
        )
        .expect("valid external witness")
    }

    /// Test 1: HostRealtime precision 10 ms, sync bound 50 ms, samples 1,000 (before) and
    /// 1,200 (after) -> earliest = 940, latest = 1,260.
    #[test]
    fn host_realtime_widen() {
        let witness = host_witness(10, 50);
        let commit = sample_commit();
        let sample = HostRealtimeSample {
            before: UtcMillis::new(1_000),
            after: Some(UtcMillis::new(1_200)),
            sync_evidence: SyncEvidence::WithinBound {
                measured_bound_ms: 15,
                record: Digest::from_bytes([0x55; 32]),
            },
        };

        let reading = witness
            .record_host_realtime(commit, sample)
            .expect("host reading");

        assert_eq!(reading.witness().as_str(), "host-test-v1");
        assert_eq!(reading.witness_revision(), witness.revision());
        assert_eq!(reading.commit(), commit);
        assert_eq!(reading.earliest(), Some(UtcMillis::new(940)));
        assert_eq!(reading.latest(), UtcMillis::new(1_260));
        assert_eq!(reading.status(), ReadingStatus::Within);

        // Precedence against period start (§32.4 / D2 §10.2).
        assert_eq!(
            reading.precedence_vs(UtcMillis::new(1_261)),
            CutoffPrecedence::BeforeCutoff
        );
        assert_eq!(
            reading.precedence_vs(UtcMillis::new(1_260)),
            CutoffPrecedence::Unresolved
        );
        assert_eq!(
            reading.precedence_vs(UtcMillis::new(1_100)),
            CutoffPrecedence::Unresolved
        );
        assert_eq!(
            reading.precedence_vs(UtcMillis::new(940)),
            CutoffPrecedence::AtOrAfterCutoff
        );

        // CommitAnchor hand-pinned 72-byte big-endian golden.
        let mut expected_anchor = Vec::with_capacity(72);
        expected_anchor.extend_from_slice(&[0x11; 32]);
        expected_anchor.extend_from_slice(&[0x22; 32]);
        expected_anchor.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 42]);
        assert_eq!(commit.to_bytes().as_slice(), expected_anchor.as_slice());
        assert_eq!(
            CommitAnchor::from_bytes(&expected_anchor).expect("decode commit anchor"),
            commit
        );

        // Canonical wire and JSON round-trip.
        let wire = reading.to_bytes();
        let decoded = ClockReading::from_bytes(&wire).expect("decode reading");
        assert_eq!(decoded, reading);
        assert_eq!(decoded.to_bytes(), wire);
        roundtrip_json(&reading);

        eprintln!(
            "witness::host_realtime_widen: precision=10 bound=50 before=1000 after=1200 -> earliest=940 latest=1260; cutoff and wire round-trip verified"
        );
    }

    /// Test 2 (and kill target for `mut-witness-before-only`): a HostRealtime reading with
    /// only a pre-write sample must be rejected and never produce a `latest` bound.
    #[test]
    fn before_only_rejected() {
        let witness = host_witness(10, 50);
        let commit = sample_commit();
        let before_only = HostRealtimeSample {
            before: UtcMillis::new(1_000),
            after: None,
            sync_evidence: SyncEvidence::WithinBound {
                measured_bound_ms: 5,
                record: Digest::from_bytes([0x66; 32]),
            },
        };

        let result = witness.record_host_realtime(commit, before_only);
        assert_eq!(
            result,
            Err(WitnessError::BeforeOnlySample),
            "before-only HostRealtime sample must be rejected rather than producing a latest bound"
        );
        eprintln!(
            "witness::before_only_rejected: pre-write-only HostRealtime sample refused with WitnessError::BeforeOnlySample"
        );
    }

    /// Test 3: ExternalTimestamp with token time 5,000 and bound 100 -> earliest = None,
    /// latest = 5,100; token over an uncommitted root, wrong root, or wrong authority is rejected.
    #[test]
    fn external_upper_only() {
        let authority = TimestampAuthorityRef::from_digest(Digest::from_bytes([0x33; 32]));
        let wrong_authority = TimestampAuthorityRef::from_digest(Digest::from_bytes([0x99; 32]));
        let witness = external_witness(authority, 0, 100);
        let commit = sample_commit();

        let token = ExternalTimestampToken {
            authority,
            covered_root: commit.head(),
            root_committed: true,
            token_time: UtcMillis::new(5_000),
            token_evidence: TokenEvidence::WithinBound {
                measured_bound_ms: 40,
                token_digest: Digest::from_bytes([0x77; 32]),
            },
        };

        let reading = witness
            .record_external_timestamp(commit, token)
            .expect("valid external timestamp reading");
        assert_eq!(reading.earliest(), None);
        assert_eq!(reading.latest(), UtcMillis::new(5_100));
        assert_eq!(reading.status(), ReadingStatus::Within);
        assert_eq!(
            reading.precedence_vs(UtcMillis::new(5_101)),
            CutoffPrecedence::BeforeCutoff
        );
        assert_eq!(
            reading.precedence_vs(UtcMillis::new(5_100)),
            CutoffPrecedence::Unresolved,
            "upper-bound-only reading at or after cutoff must stay Unresolved, never AtOrAfterCutoff"
        );

        // Prepared/uncommitted root is ineligible.
        let uncommitted = ExternalTimestampToken {
            root_committed: false,
            ..token
        };
        assert_eq!(
            witness.record_external_timestamp(commit, uncommitted),
            Err(WitnessError::UncommittedRoot)
        );

        // Wrong committed root is ineligible.
        let wrong_root = ExternalTimestampToken {
            covered_root: CellCommitRef::from_digest(Digest::from_bytes([0xee; 32])),
            ..token
        };
        assert_eq!(
            witness.record_external_timestamp(commit, wrong_root),
            Err(WitnessError::CoveredRootMismatch)
        );

        // Wrong authority is ineligible.
        let bad_auth = ExternalTimestampToken {
            authority: wrong_authority,
            ..token
        };
        assert_eq!(
            witness.record_external_timestamp(commit, bad_auth),
            Err(WitnessError::AuthorityMismatch)
        );

        eprintln!(
            "witness::external_upper_only: token_time=5000 bound=100 -> earliest=None latest=5100; uncommitted, wrong-root and wrong-authority tokens refused"
        );
    }

    /// Test 4: SimulatedEpoch reading equals `epoch.at(tick)` and is identical across two runs.
    #[test]
    fn simulated_pure() {
        let reg = ClockWitnessRegistry::embedded().expect("load committed clock_witnesses.toml");
        let sim_id: ClockWitnessId = "sim-sealed-v1".parse().unwrap();
        let witness = reg.get(&sim_id).expect("sim-sealed-v1 row");
        let ClockSource::SimulatedEpoch { epoch } = witness.source() else {
            panic!("expected SimulatedEpoch source for sim-sealed-v1");
        };
        let commit = sample_commit();
        let tick = Tick::new(42_500);

        let run1 = witness
            .record_simulated_epoch(commit, tick)
            .expect("simulated reading run 1");
        let run2 = witness
            .record_simulated_epoch(commit, tick)
            .expect("simulated reading run 2");

        // Hand-pinned literal: 2026-01-01T00:00:00Z (1_767_225_600_000) + 42_500.
        let expected_ms = UtcMillis::new(1_767_225_642_500);
        assert_eq!(epoch.at(tick).unwrap(), expected_ms);
        assert_eq!(run1.earliest(), Some(expected_ms));
        assert_eq!(run1.latest(), expected_ms);
        assert_eq!(run1.status(), ReadingStatus::Within);
        assert_eq!(run1, run2);
        assert_eq!(run1.to_bytes(), run2.to_bytes());

        // Negative tick prior to scenario origin.
        let prior = witness
            .record_simulated_epoch(commit, Tick::new(-1_000))
            .expect("negative tick reading");
        assert_eq!(prior.earliest(), Some(UtcMillis::new(1_767_225_599_000)));
        assert_eq!(prior.latest(), UtcMillis::new(1_767_225_599_000));

        // Direct construction matches registry epoch.
        let direct_epoch = ScenarioEpoch::new(
            UtcMillis::new(1_767_225_600_000),
            "0000000000000000000000000000000000000000000000000000000000000001"
                .parse()
                .unwrap(),
        );
        assert_eq!(epoch, direct_epoch);

        eprintln!(
            "witness::simulated_pure: sim-sealed-v1 at tick=42500 -> 1767225642500 identical across two runs"
        );
    }

    /// Test 5: Evidence that cannot show the declared bound yields `BoundExceeded` (never a
    /// tighter interval); missing evidence yields `EvidenceMissing`; neither confers eligibility.
    #[test]
    fn bound_exceeded() {
        let witness = host_witness(10, 50);
        let commit = sample_commit();

        // Explicit BoundExceeded telemetry widens outward using max(declared, measured).
        let exceeded = witness
            .record_host_realtime(
                commit,
                HostRealtimeSample {
                    before: UtcMillis::new(1_000),
                    after: Some(UtcMillis::new(1_200)),
                    sync_evidence: SyncEvidence::BoundExceeded {
                        measured_bound_ms: 120,
                        record: Digest::from_bytes([0x81; 32]),
                    },
                },
            )
            .expect("bound exceeded reading");
        assert_eq!(exceeded.status(), ReadingStatus::BoundExceeded);
        assert_eq!(exceeded.earliest(), Some(UtcMillis::new(870)));
        assert_eq!(exceeded.latest(), UtcMillis::new(1_330));
        assert_eq!(
            exceeded.precedence_vs(UtcMillis::new(99_999)),
            CutoffPrecedence::Unresolved,
            "BoundExceeded must never establish prospective eligibility"
        );

        // Claimed WithinBound whose measured_bound_ms (75) exceeds declared bound (50).
        let over_declared = witness
            .record_host_realtime(
                commit,
                HostRealtimeSample {
                    before: UtcMillis::new(1_000),
                    after: Some(UtcMillis::new(1_200)),
                    sync_evidence: SyncEvidence::WithinBound {
                        measured_bound_ms: 75,
                        record: Digest::from_bytes([0x82; 32]),
                    },
                },
            )
            .expect("over-declared bound reading");
        assert_eq!(over_declared.status(), ReadingStatus::BoundExceeded);
        assert_eq!(over_declared.earliest(), Some(UtcMillis::new(915)));
        assert_eq!(over_declared.latest(), UtcMillis::new(1_285));

        // Backward host clock step (before > after) yields BoundExceeded, never a tighter interval.
        let stepped = witness
            .record_host_realtime(
                commit,
                HostRealtimeSample {
                    before: UtcMillis::new(1_200),
                    after: Some(UtcMillis::new(1_100)),
                    sync_evidence: SyncEvidence::WithinBound {
                        measured_bound_ms: 10,
                        record: Digest::from_bytes([0x83; 32]),
                    },
                },
            )
            .expect("stepped reading");
        assert_eq!(stepped.status(), ReadingStatus::BoundExceeded);
        assert_eq!(stepped.earliest(), Some(UtcMillis::new(1_040)));
        assert_eq!(stepped.latest(), UtcMillis::new(1_260));

        // Missing host sync evidence -> EvidenceMissing.
        let missing = witness
            .record_host_realtime(
                commit,
                HostRealtimeSample {
                    before: UtcMillis::new(1_000),
                    after: Some(UtcMillis::new(1_200)),
                    sync_evidence: SyncEvidence::Missing,
                },
            )
            .expect("missing evidence reading");
        assert_eq!(missing.status(), ReadingStatus::EvidenceMissing);
        assert_eq!(missing.earliest(), Some(UtcMillis::new(940)));
        assert_eq!(missing.latest(), UtcMillis::new(1_260));
        assert_eq!(
            missing.precedence_vs(UtcMillis::new(99_999)),
            CutoffPrecedence::Unresolved,
            "EvidenceMissing must never establish prospective eligibility"
        );

        // ExternalTimestamp BoundExceeded and EvidenceMissing.
        let authority = TimestampAuthorityRef::from_digest(Digest::from_bytes([0x33; 32]));
        let ext = external_witness(authority, 0, 100);
        let ext_exceeded = ext
            .record_external_timestamp(
                commit,
                ExternalTimestampToken {
                    authority,
                    covered_root: commit.head(),
                    root_committed: true,
                    token_time: UtcMillis::new(5_000),
                    token_evidence: TokenEvidence::BoundExceeded {
                        measured_bound_ms: 250,
                        token_digest: Digest::from_bytes([0x84; 32]),
                    },
                },
            )
            .expect("external bound exceeded");
        assert_eq!(ext_exceeded.status(), ReadingStatus::BoundExceeded);
        assert_eq!(ext_exceeded.earliest(), None);
        assert_eq!(ext_exceeded.latest(), UtcMillis::new(5_250));
        assert_eq!(
            ext_exceeded.precedence_vs(UtcMillis::new(99_999)),
            CutoffPrecedence::Unresolved
        );

        let ext_missing = ext
            .record_external_timestamp(
                commit,
                ExternalTimestampToken {
                    authority,
                    covered_root: commit.head(),
                    root_committed: true,
                    token_time: UtcMillis::new(5_000),
                    token_evidence: TokenEvidence::Missing,
                },
            )
            .expect("external missing evidence");
        assert_eq!(ext_missing.status(), ReadingStatus::EvidenceMissing);
        assert_eq!(ext_missing.earliest(), None);
        assert_eq!(ext_missing.latest(), UtcMillis::new(5_100));

        eprintln!(
            "witness::bound_exceeded: verified BoundExceeded, backward step, and EvidenceMissing across HostRealtime and ExternalTimestamp"
        );
    }

    /// Test 6: Committed `registries/clock_witnesses.toml` validates; missing `scale` or
    /// `conversion` fails; a changed bound without a new `revision` fails.
    #[test]
    fn registry_schema() {
        let reg = ClockWitnessRegistry::embedded().expect("committed clock_witnesses.toml");
        assert_eq!(reg.len(), 2);

        let sim = reg
            .get(&"sim-sealed-v1".parse().unwrap())
            .expect("sim-sealed-v1");
        assert_eq!(
            sim.revision().to_string(),
            "5dc4708fe1e86bca131d2b0591179182d86d83e54517390233fededb05f14d16"
        );
        assert_eq!(sim.precision_ms(), 0);
        assert_eq!(sim.uncertainty_bound_ms(), 0);

        let local = reg
            .get(&"local-host-profile-v1".parse().unwrap())
            .expect("local-host-profile-v1");
        assert_eq!(
            local.revision().to_string(),
            "0dc1dc0e080810e856ff7395b302a4f2248aa680ddec2b26e90a152da0022110"
        );
        assert_eq!(local.precision_ms(), 10);
        assert_eq!(local.uncertainty_bound_ms(), 50);

        // Missing `scale` fails validation.
        let missing_scale =
            CLOCK_WITNESSES_TOML.replacen("scale = { kind = \"PosixMs\" }\n", "", 1);
        assert_ne!(missing_scale, CLOCK_WITNESSES_TOML);
        assert!(matches!(
            ClockWitnessRegistry::from_toml(&missing_scale),
            Err(WitnessError::InvalidRegistry(_))
        ));

        // Missing `conversion` fails validation.
        let missing_conversion =
            CLOCK_WITNESSES_TOML.replacen("conversion = { kind = \"RefuseLeapLabels\" }\n", "", 1);
        assert_ne!(missing_conversion, CLOCK_WITNESSES_TOML);
        assert!(matches!(
            ClockWitnessRegistry::from_toml(&missing_conversion),
            Err(WitnessError::InvalidRegistry(_))
        ));

        // Changed uncertainty_bound_ms without a new revision fails with RevisionMismatch.
        let stale_revision = CLOCK_WITNESSES_TOML.replacen(
            "uncertainty_bound_ms = 50\n",
            "uncertainty_bound_ms = 75\n",
            1,
        );
        assert_ne!(stale_revision, CLOCK_WITNESSES_TOML);
        assert!(matches!(
            ClockWitnessRegistry::from_toml(&stale_revision),
            Err(WitnessError::RevisionMismatch { ref id, .. }) if id == "local-host-profile-v1"
        ));

        // Changed precision_ms without a new revision also fails with RevisionMismatch.
        let stale_precision =
            CLOCK_WITNESSES_TOML.replacen("precision_ms = 10\n", "precision_ms = 20\n", 1);
        assert!(matches!(
            ClockWitnessRegistry::from_toml(&stale_precision),
            Err(WitnessError::RevisionMismatch { ref id, .. }) if id == "local-host-profile-v1"
        ));

        // Smeared scale without SmearInverse conversion fails ScalePolicyMismatch.
        let bad_smear = r#"
schema_version = 1

[[witness]]
id = "bad-smear-v1"
revision = "0000000000000000000000000000000000000000000000000000000000000000"
source = { kind = "HostRealtime", sync_policy = "0000000000000000000000000000000000000000000000000000000000000002" }
scale = { kind = "Smeared", function_id = 7 }
conversion = { kind = "RefuseLeapLabels" }
precision_ms = 10
uncertainty_bound_ms = 50
"#;
        assert!(matches!(
            ClockWitnessRegistry::from_toml(bad_smear),
            Err(WitnessError::ScalePolicyMismatch(_))
        ));

        // Valid ExternalTimestamp + Smeared/SmearInverse row with independently pinned revision.
        let valid_tsa_smeared = r#"
schema_version = 1

[[witness]]
id = "tsa-smeared-test-v1"
revision = "f78699a1c877e1d44832bffcaea74bb9e8b0e485d947f32657b9cd777de3e4b0"
source = { kind = "ExternalTimestamp", authority = "3333333333333333333333333333333333333333333333333333333333333333" }
scale = { kind = "Smeared", function_id = 7 }
conversion = { kind = "SmearInverse", function_id = 7, table = "4444444444444444444444444444444444444444444444444444444444444444" }
precision_ms = 0
uncertainty_bound_ms = 100
"#;
        let tsa_reg = ClockWitnessRegistry::from_toml(valid_tsa_smeared)
            .expect("valid ExternalTimestamp + Smeared row");
        let tsa = tsa_reg
            .get(&"tsa-smeared-test-v1".parse().unwrap())
            .expect("tsa row");
        assert_eq!(
            tsa.scale(),
            TimeScale::Smeared {
                function: SmearFunctionId::from_registered(7)
            }
        );
        assert_eq!(
            tsa.conversion(),
            ConversionPolicy::SmearInverse {
                function: SmearFunctionId::from_registered(7),
                table: "4444444444444444444444444444444444444444444444444444444444444444"
                    .parse()
                    .unwrap(),
            }
        );

        eprintln!(
            "witness::registry_schema: committed registry (2 rows) verified; missing scale/conversion, stale revision, and scale/policy mismatch refused"
        );
    }

    /// Test 7 (and kill target for `mut-witness-host-clock-read`): replay reconstructs stored
    /// readings strictly from content-addressed evidence with `DisabledHostClock` (panics on
    /// any host-clock read).
    #[test]
    fn replay_no_host_clock() {
        let commit = sample_commit();

        // 1. HostRealtime reading replayed with DisabledHostClock.
        let host = host_witness(10, 50);
        let host_sample = HostRealtimeSample {
            before: UtcMillis::new(1_000),
            after: Some(UtcMillis::new(1_200)),
            sync_evidence: SyncEvidence::WithinBound {
                measured_bound_ms: 15,
                record: Digest::from_bytes([0x55; 32]),
            },
        };
        let host_reading = host
            .record_host_realtime(commit, host_sample)
            .expect("record host");
        let host_bytes = ClockEvidence::HostRealtime(host_sample).to_bytes();
        let host_replayed = host
            .replay_from_evidence(
                commit,
                host_reading.evidence(),
                &host_bytes,
                &DisabledHostClock,
            )
            .expect("replay host reading without host clock");
        assert_eq!(host_replayed, host_reading);
        assert_eq!(host_replayed.to_bytes(), host_reading.to_bytes());

        // Tampered evidence bytes are refused by content hash check.
        let mut tampered = host_bytes.clone();
        tampered[1] ^= 0xff;
        assert!(matches!(
            host.replay_from_evidence(
                commit,
                host_reading.evidence(),
                &tampered,
                &DisabledHostClock
            ),
            Err(WitnessError::EvidenceDigestMismatch { .. })
        ));

        // 2. ExternalTimestamp reading replayed with DisabledHostClock.
        let authority = TimestampAuthorityRef::from_digest(Digest::from_bytes([0x33; 32]));
        let ext = external_witness(authority, 0, 100);
        let token = ExternalTimestampToken {
            authority,
            covered_root: commit.head(),
            root_committed: true,
            token_time: UtcMillis::new(5_000),
            token_evidence: TokenEvidence::WithinBound {
                measured_bound_ms: 20,
                token_digest: Digest::from_bytes([0x77; 32]),
            },
        };
        let ext_reading = ext
            .record_external_timestamp(commit, token)
            .expect("record external");
        let ext_bytes = ClockEvidence::ExternalTimestamp(token).to_bytes();
        let ext_replayed = ext
            .replay_from_evidence(
                commit,
                ext_reading.evidence(),
                &ext_bytes,
                &DisabledHostClock,
            )
            .expect("replay external reading without host clock");
        assert_eq!(ext_replayed, ext_reading);
        assert_eq!(ext_replayed.to_bytes(), ext_reading.to_bytes());

        // 3. SimulatedEpoch reading replayed with DisabledHostClock.
        let reg = ClockWitnessRegistry::embedded().expect("embedded registry");
        let sim = reg
            .get(&"sim-sealed-v1".parse().unwrap())
            .expect("sim-sealed-v1");
        let sim_reading = sim
            .record_simulated_epoch(commit, Tick::new(42_500))
            .expect("record simulated");
        let sim_bytes = ClockEvidence::SimulatedEpoch {
            tick: Tick::new(42_500),
        }
        .to_bytes();
        let sim_replayed = sim
            .replay_from_evidence(
                commit,
                sim_reading.evidence(),
                &sim_bytes,
                &DisabledHostClock,
            )
            .expect("replay simulated reading without host clock");
        assert_eq!(sim_replayed, sim_reading);
        assert_eq!(sim_replayed.to_bytes(), sim_reading.to_bytes());

        eprintln!(
            "witness::replay_no_host_clock: HostRealtime, ExternalTimestamp, and SimulatedEpoch readings reconstructed from evidence hashes with DisabledHostClock; tampered evidence refused"
        );
    }

    /// Test 9: `RecordStamp` canonical encode -> decode -> re-encode byte equality (hand-pinned
    /// 40-byte golden) and verification that `registries/key_sites.toml` guards `RecordStamp`
    /// (live `xtask check-caps` enforcement is covered in `xtask/tests/caps.rs::record_stamp_construction_lint`).
    #[test]
    fn record_stamp_shape() {
        let stamp = RecordStamp::new_checked(
            UtcMillis::new(0x0102_0304_0506_0708),
            AnchorRef::from_digest(Digest::from_bytes([0xab; 32])),
        );
        assert_eq!(
            stamp.first_known_at(),
            UtcMillis::new(0x0102_0304_0506_0708)
        );
        assert_eq!(
            stamp.committed_at(),
            AnchorRef::from_digest(Digest::from_bytes([0xab; 32]))
        );

        let mut expected = vec![0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
        expected.extend_from_slice(&[0xab; 32]);
        let encoded = stamp.to_bytes();
        assert_eq!(encoded.as_slice(), expected.as_slice());

        let decoded = RecordStamp::from_bytes(&encoded).expect("decode RecordStamp");
        assert_eq!(decoded, stamp);
        assert_eq!(decoded.to_bytes(), encoded);
        roundtrip_json(&stamp);

        // Truncated and trailing-byte encodings are refused.
        assert!(RecordStamp::from_bytes(&encoded[..39]).is_err());
        let mut trailing = encoded.to_vec();
        trailing.push(0);
        assert!(RecordStamp::from_bytes(&trailing).is_err());

        // Committed key_sites.toml guards RecordStamp::new_checked.
        let key_sites = include_str!("../../../registries/key_sites.toml");
        let parsed: toml::Table =
            toml::from_str(key_sites).expect("parse registries/key_sites.toml");
        let guard = parsed["guard"].as_table().expect("[guard] table");
        let types: Vec<&str> = guard["types"]
            .as_array()
            .expect("guard.types")
            .iter()
            .map(|v| v.as_str().expect("type string"))
            .collect();
        let ctors: Vec<&str> = guard["constructors"]
            .as_array()
            .expect("guard.constructors")
            .iter()
            .map(|v| v.as_str().expect("ctor string"))
            .collect();
        assert!(
            types.contains(&"RecordStamp"),
            "registries/key_sites.toml [guard].types must include RecordStamp"
        );
        assert!(
            ctors.contains(&"new_checked"),
            "registries/key_sites.toml [guard].constructors must include new_checked"
        );

        eprintln!(
            "witness::record_stamp_shape: 40-byte canonical RecordStamp golden round-trips and key_sites.toml guards RecordStamp::new_checked"
        );
    }
}
