use frr_core::{
    Digest,
    ids::{ClaimRef, EvidenceCutId},
    money::{
        CrossRate, CrossRateLeg, Currency, ExactMonetaryArithmetic, FxLegDirection, FxRate,
        FxRateKind, FxRateRecord, FxReceipt, FxSelectionRequest, FxSelectionWitness,
        FxVerificationFault, MonetaryArithmetic, Money, MoneyFault, MoneyRegistryBinding,
        daily_rate, select_rate,
    },
    quantity::{ConversionLawId, Rational, ReportScale, Rounding},
    time::{CivilDate, UtcMillis},
};

fn digest(value: u8) -> Digest {
    Digest::from_bytes([value; 32])
}
fn date(day: u8) -> CivilDate {
    CivilDate::new(2026, 11, day).unwrap()
}
fn law() -> ConversionLawId {
    ConversionLawId::from_registered(7)
}
fn policy(rounding: Rounding) -> ReportScale {
    ReportScale::new(0, rounding, law()).unwrap()
}
fn cut(day: u8) -> UtcMillis {
    UtcMillis::new(date(day).start_of_day().unwrap().get() + 18 * 3_600_000)
}
fn rate(from: Currency, to: Currency, num: u128, den: u128) -> FxRate {
    FxRate::new(
        from,
        to,
        num,
        den,
        date(27),
        FxRateKind::DailyReference,
        ClaimRef::from_digest(digest(1)),
        law(),
        digest(2),
    )
    .unwrap()
}
fn witness(day: u8, field: &str) -> FxSelectionWitness {
    FxSelectionWitness {
        purpose: digest(3),
        principal_cut: EvidenceCutId::from_digest(digest(6)),
        source_series: "fixture-series".into(),
        source_field: field.into(),
        source_release: digest(4),
        admission: digest(5),
        observation_date: date(day),
        applies_from: date(day),
        applies_until: date(day).checked_add_days(1).unwrap(),
        published_at: UtcMillis::new(cut(day).get() - 2_000),
        available_at: UtcMillis::new(cut(day).get() - 1_000),
        information_cut: cut(day),
        source_scale: 2,
        target_scale: 2,
    }
}
fn record(
    from: Currency,
    to: Currency,
    num: u128,
    den: u128,
    witness: FxSelectionWitness,
) -> FxRateRecord {
    let rate = FxRate::new(
        from,
        to,
        num,
        den,
        witness.observation_date,
        FxRateKind::DailyReference,
        ClaimRef::from_digest(digest(1)),
        law(),
        witness.digest(),
    )
    .unwrap();
    FxRateRecord::new(rate, witness).unwrap()
}
fn translate(amount: i128, quote: &FxRate, rounding: Rounding) -> (Money, FxReceipt) {
    ExactMonetaryArithmetic
        .translate(Money::new(amount, quote.from()), quote, policy(rounding))
        .unwrap()
}

mod money {
    use super::*;

    #[test]
    fn checked_currency_and_overflow() {
        eprintln!(
            "checking mixed currencies, i128 limits and the widened freight-charge numerator"
        );
        let usd = Money::new(100, Currency::Usd);
        let cad = Money::new(100, Currency::Cad);
        assert_eq!(usd.checked_add(cad), Err(MoneyFault::CurrencyMismatch));
        assert_eq!(usd.checked_sub(cad), Err(MoneyFault::CurrencyMismatch));
        assert_eq!(
            ExactMonetaryArithmetic.checked_add(usd, cad),
            Err(MoneyFault::CurrencyMismatch)
        );
        assert_eq!(
            usd.checked_add(usd).unwrap(),
            Money::new(200, Currency::Usd)
        );
        assert_eq!(
            Money::new(i128::MAX, Currency::Usd).checked_add(Money::new(1, Currency::Usd)),
            Err(MoneyFault::Overflow)
        );
        assert_eq!(
            Money::new(i128::MIN, Currency::Mxn).checked_neg(),
            Err(MoneyFault::Overflow)
        );
        assert_eq!(
            Money::new(i128::MIN, Currency::Usd).checked_mul_integer(-1),
            Err(MoneyFault::Overflow)
        );
        assert_eq!(
            Money::new(i128::MAX, Currency::Usd).checked_mul_integer(2),
            Err(MoneyFault::Overflow)
        );
        let numerator = Money::new(1_640_000_000_000_000_000_000, Currency::Usd)
            .checked_mul_integer(40_000)
            .unwrap()
            .checked_mul_integer(100_000)
            .unwrap();
        assert_eq!(
            numerator.minor(),
            6_560_000_000_000_000_000_000_000_000_000_i128
        );
        assert!(numerator.minor() > i128::from(i64::MAX));
    }

    #[test]
    fn decimal_roundtrip() {
        eprintln!(
            "checking canonical decimal strings retain every bit of extreme monetary amounts"
        );
        for (amount, expected_minor_text) in [
            (i128::MIN, "-170141183460469231731687303715884105728"),
            (i128::MAX, "170141183460469231731687303715884105727"),
            (0, "0"),
            (-1, "-1"),
            (9_007_199_254_740_993, "9007199254740993"),
        ] {
            let money = Money::new(amount, Currency::Mxn);
            let json = serde_json::to_string(&money).unwrap();
            assert_eq!(
                json,
                format!(r#"{{"minor":"{expected_minor_text}","currency":"Mxn"}}"#)
            );
            assert_eq!(serde_json::from_str::<Money>(&json).unwrap(), money);
            assert_eq!(&money.to_bytes()[1..], &amount.to_be_bytes());
        }
        for invalid in [
            "+1",
            "-0",
            "01",
            "-01",
            " 1",
            "1 ",
            "1.0",
            "1e2",
            "",
            "--1",
            "170141183460469231731687303715884105728",
            "-170141183460469231731687303715884105729",
        ] {
            let text = serde_json::json!({ "minor": invalid, "currency": "Usd" }).to_string();
            assert!(
                serde_json::from_str::<Money>(&text).is_err(),
                "noncanonical amount {invalid:?}"
            );
        }
        assert!(serde_json::from_str::<Money>(r#"{"minor":100,"currency":"Usd"}"#).is_err());
        assert!(serde_json::from_str::<Money>(r#"{"minor":"1","currency":"Eur"}"#).is_err());
    }

    #[test]
    fn registry_identity_is_not_a_bare_unit_index() {
        eprintln!(
            "checking equal local unit indices do not alias distinct registries, currencies or scales"
        );
        let bound = MoneyRegistryBinding::from_registered(digest(10), 1, Currency::Usd, 2).unwrap();
        assert_eq!(bound.require_same(bound), Ok(()));
        for other in [
            MoneyRegistryBinding::from_registered(digest(11), 1, Currency::Usd, 2).unwrap(),
            MoneyRegistryBinding::from_registered(digest(10), 2, Currency::Usd, 2).unwrap(),
            MoneyRegistryBinding::from_registered(digest(10), 1, Currency::Cad, 2).unwrap(),
            MoneyRegistryBinding::from_registered(digest(10), 1, Currency::Usd, 4).unwrap(),
        ] {
            assert_eq!(bound.require_same(other), Err(MoneyFault::RegistryAlias));
        }
        assert_eq!(bound.scale(), 2);
        assert_eq!(bound.registry(), digest(10));
        assert_eq!(bound.unit(), 1);
        assert_eq!(bound.currency(), Currency::Usd);
        assert_eq!(
            serde_json::from_str::<MoneyRegistryBinding>(&serde_json::to_string(&bound).unwrap())
                .unwrap(),
            bound
        );
        assert!(MoneyRegistryBinding::from_registered(digest(10), 1, Currency::Usd, 39).is_err());
    }
}

mod fx {
    use super::*;

    #[test]
    fn signed_ties_and_residuals() {
        eprintln!(
            "checking both signs, even/odd ties and exact reconstruction under each rounding law"
        );
        let quote = rate(Currency::Usd, Currency::Cad, 1, 2);
        for (rounding, input, expected, residual_num) in [
            (Rounding::HalfEven, 1, 0, 1),
            (Rounding::HalfEven, -1, 0, -1),
            (Rounding::HalfEven, 3, 2, -1),
            (Rounding::HalfEven, -3, -2, 1),
            (Rounding::TowardZero, 1, 0, 1),
            (Rounding::TowardZero, -1, 0, -1),
            (Rounding::Floor, 1, 0, 1),
            (Rounding::Floor, -1, -1, 1),
            (Rounding::Ceiling, 1, 1, -1),
            (Rounding::Ceiling, -1, 0, -1),
        ] {
            let (output, receipt) = translate(input, &quote, rounding);
            assert_eq!(
                output,
                Money::new(expected, Currency::Cad),
                "{rounding:?} input {input}"
            );
            assert_eq!(
                receipt.residual().value(),
                Rational::new(residual_num, 2).unwrap()
            );
            let reconstructed = Rational::from_integer(output.minor())
                .checked_add(receipt.residual().value())
                .unwrap();
            assert_eq!(reconstructed, Rational::new(input, 2).unwrap());
            assert_eq!(receipt.residual().law(), law());
            assert_eq!(receipt.verify(&quote), Ok(()));
        }
        for input in [1, -1] {
            assert_eq!(
                ExactMonetaryArithmetic.translate(
                    Money::new(input, Currency::Usd),
                    &quote,
                    policy(Rounding::ExactRequired)
                ),
                Err(MoneyFault::InexactRounding)
            );
        }
        assert_eq!(translate(2, &quote, Rounding::ExactRequired).0.minor(), 1);
    }

    #[test]
    fn direction_law_and_minor_unit_scale_are_checked() {
        eprintln!(
            "checking reversed direction, wrong law, fractional minor-unit policy and zero quote refusal"
        );
        let quote = rate(Currency::Cad, Currency::Usd, 1, 2);
        assert_eq!(
            ExactMonetaryArithmetic.translate(
                Money::new(100, Currency::Usd),
                &quote,
                policy(Rounding::HalfEven)
            ),
            Err(MoneyFault::RateDirectionMismatch)
        );
        let amount = Money::new(100, Currency::Cad);
        let wrong_law =
            ReportScale::new(0, Rounding::HalfEven, ConversionLawId::from_registered(99)).unwrap();
        assert_eq!(
            ExactMonetaryArithmetic.translate(amount, &quote, wrong_law),
            Err(MoneyFault::MissingRate)
        );
        let fractional = ReportScale::new(2, Rounding::HalfEven, law()).unwrap();
        assert_eq!(
            ExactMonetaryArithmetic.translate(amount, &quote, fractional),
            Err(MoneyFault::InexactRounding)
        );
        for (num, den) in [(0, 1), (1, 0), (0, 0)] {
            assert_eq!(
                FxRate::new(
                    Currency::Usd,
                    Currency::Mxn,
                    num,
                    den,
                    date(27),
                    FxRateKind::DailyReference,
                    ClaimRef::from_digest(digest(1)),
                    law(),
                    digest(2)
                ),
                Err(MoneyFault::MissingRate)
            );
        }
    }

    #[test]
    fn full_width_quotes_and_checked_products() {
        eprintln!(
            "checking wide exact products, signed minimum, reduced u128 quotes and overflow refusal"
        );
        let quote = rate(Currency::Usd, Currency::Cad, 137_000_000, 100_000_000);
        assert_eq!(
            translate(2_500_000_000_000, &quote, Rounding::ExactRequired)
                .0
                .minor(),
            3_425_000_000_000
        );
        let identity = rate(Currency::Usd, Currency::Cad, u128::MAX, u128::MAX);
        assert_eq!(identity.numerator(), 1);
        assert_eq!(identity.denominator().get(), 1);
        assert_eq!(
            translate(i128::MIN, &identity, Rounding::ExactRequired)
                .0
                .minor(),
            i128::MIN
        );
        let nearly_one = rate(Currency::Usd, Currency::Cad, u128::MAX, u128::MAX - 1);
        let (one, receipt) = translate(1, &nearly_one, Rounding::HalfEven);
        assert_eq!(one.minor(), 1);
        assert_eq!(
            receipt.residual().value(),
            Rational::new(1, u128::MAX - 1).unwrap()
        );
        let twice = rate(Currency::Usd, Currency::Cad, 2, 1);
        assert_eq!(
            ExactMonetaryArithmetic.translate(
                Money::new(i128::MAX, Currency::Usd),
                &twice,
                policy(Rounding::HalfEven)
            ),
            Err(MoneyFault::Overflow)
        );
        let extreme = rate(Currency::Usd, Currency::Cad, u128::MAX, 1);
        assert_eq!(
            ExactMonetaryArithmetic.translate(
                Money::new(2, Currency::Usd),
                &extreme,
                policy(Rounding::HalfEven)
            ),
            Err(MoneyFault::Overflow)
        );
    }

    #[test]
    fn canonical_rates_bind_every_selection_sensitive_field() {
        eprintln!(
            "checking normalized quote identity and direction/vintage/kind/evidence/law/selection bindings"
        );
        let base = rate(Currency::Usd, Currency::Cad, 135, 100);
        assert_eq!(base, rate(Currency::Usd, Currency::Cad, 27, 20));
        assert!(base.canonical_bytes().starts_with(b"frr:fx-rate:v1\0"));
        for other in [
            FxRate::new(
                Currency::Cad,
                Currency::Usd,
                27,
                20,
                date(27),
                base.rate_kind(),
                base.evidence(),
                law(),
                base.selection(),
            )
            .unwrap(),
            FxRate::new(
                Currency::Usd,
                Currency::Mxn,
                27,
                20,
                date(27),
                base.rate_kind(),
                base.evidence(),
                law(),
                base.selection(),
            )
            .unwrap(),
            FxRate::new(
                Currency::Usd,
                Currency::Cad,
                28,
                20,
                date(27),
                base.rate_kind(),
                base.evidence(),
                law(),
                base.selection(),
            )
            .unwrap(),
            FxRate::new(
                Currency::Usd,
                Currency::Cad,
                27,
                20,
                date(28),
                base.rate_kind(),
                base.evidence(),
                law(),
                base.selection(),
            )
            .unwrap(),
            FxRate::new(
                Currency::Usd,
                Currency::Cad,
                27,
                20,
                date(27),
                FxRateKind::PeriodEnd,
                base.evidence(),
                law(),
                base.selection(),
            )
            .unwrap(),
            FxRate::new(
                Currency::Usd,
                Currency::Cad,
                27,
                20,
                date(27),
                base.rate_kind(),
                ClaimRef::from_digest(digest(9)),
                law(),
                base.selection(),
            )
            .unwrap(),
            FxRate::new(
                Currency::Usd,
                Currency::Cad,
                27,
                20,
                date(27),
                base.rate_kind(),
                base.evidence(),
                ConversionLawId::from_registered(8),
                base.selection(),
            )
            .unwrap(),
            FxRate::new(
                Currency::Usd,
                Currency::Cad,
                27,
                20,
                date(27),
                base.rate_kind(),
                base.evidence(),
                law(),
                digest(8),
            )
            .unwrap(),
        ] {
            assert_ne!(base.digest(), other.digest());
        }
        let extreme = rate(Currency::Usd, Currency::Cad, u128::MAX, u128::MAX - 1);
        let json = serde_json::to_string(&extreme).unwrap();
        assert!(json.contains(&format!(r#""numerator":"{}""#, u128::MAX)));
        assert_eq!(serde_json::from_str::<FxRate>(&json).unwrap(), extreme);
        let mut invalid = serde_json::to_value(base).unwrap();
        invalid["denominator"] = serde_json::json!("0");
        assert!(serde_json::from_value::<FxRate>(invalid).is_err());
    }

    #[test]
    fn receipts_replay_and_refuse_tampering() {
        eprintln!("checking serialized FX receipts are recomputed against the addressed rate");
        let quote = rate(Currency::Usd, Currency::Cad, 27, 20);
        let (_, receipt) = translate(101, &quote, Rounding::HalfEven);
        let json = serde_json::to_string(&receipt).unwrap();
        let restored: FxReceipt = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, receipt);
        assert_eq!(restored.verify(&quote), Ok(()));
        assert_eq!(
            receipt.verify(&rate(Currency::Usd, Currency::Cad, 28, 20)),
            Err(FxVerificationFault::WrongRate)
        );
        for field in ["input", "output"] {
            let mut changed = serde_json::to_value(receipt).unwrap();
            changed[field]["minor"] = serde_json::json!("999");
            let forged: FxReceipt = serde_json::from_value(changed).unwrap();
            assert!(forged.verify(&quote).is_err(), "forged {field}");
        }
        let mut changed = serde_json::to_value(receipt).unwrap();
        changed["residual"]["numerator"] = serde_json::json!("999");
        let forged: FxReceipt = serde_json::from_value(changed).unwrap();
        assert_eq!(
            forged.verify(&quote),
            Err(FxVerificationFault::InconsistentReceipt)
        );
    }

    #[test]
    fn cross_rate_18() {
        eprintln!("checking 1.35 CAD/USD divided by 0.075 CAD/MXN gives exactly 18 MXN/USD");
        let usd = record(
            Currency::Usd,
            Currency::Cad,
            135,
            100,
            witness(27, "CAD-per-USD"),
        );
        let mxn = record(
            Currency::Mxn,
            Currency::Cad,
            75,
            1000,
            witness(27, "CAD-per-MXN"),
        );
        let cross = CrossRate::compose(
            vec![
                CrossRateLeg {
                    record: usd,
                    direction: FxLegDirection::Forward,
                },
                CrossRateLeg {
                    record: mxn,
                    direction: FxLegDirection::Inverse,
                },
            ],
            cut(27),
            ClaimRef::from_digest(digest(8)),
            law(),
        )
        .unwrap();
        assert_eq!(cross.rate().from(), Currency::Usd);
        assert_eq!(cross.rate().to(), Currency::Mxn);
        assert_eq!(cross.rate().numerator(), 18);
        assert_eq!(cross.rate().denominator().get(), 1);
        assert_eq!(cross.legs().len(), 2);
        let (output, receipt) = cross
            .translate(
                Money::new(1000, Currency::Usd),
                policy(Rounding::ExactRequired),
            )
            .unwrap();
        assert_eq!(output, Money::new(18000, Currency::Mxn));
        assert_eq!(receipt.residual().value(), Rational::ZERO);
        assert_eq!(receipt.verify(cross.rate()), Ok(()));
    }

    #[test]
    fn cross_rate_rounds_only_after_composition() {
        eprintln!("checking an intermediate one-third cent is retained until the final conversion");
        let first = record(Currency::Usd, Currency::Cad, 1, 3, witness(27, "USD-CAD"));
        let second = record(Currency::Cad, Currency::Mxn, 3, 1, witness(27, "CAD-MXN"));
        let first_rounded = translate(1, first.rate(), Rounding::Floor).0;
        assert_eq!(
            translate(first_rounded.minor(), second.rate(), Rounding::Floor)
                .0
                .minor(),
            0,
            "the intermediate-rounding mutant loses the cent"
        );
        let cross = CrossRate::compose(
            vec![
                CrossRateLeg {
                    record: first.clone(),
                    direction: FxLegDirection::Forward,
                },
                CrossRateLeg {
                    record: second.clone(),
                    direction: FxLegDirection::Forward,
                },
            ],
            cut(27),
            ClaimRef::from_digest(digest(8)),
            law(),
        )
        .unwrap();
        assert_eq!(
            cross
                .translate(
                    Money::new(1, Currency::Usd),
                    policy(Rounding::ExactRequired)
                )
                .unwrap()
                .0
                .minor(),
            1
        );
        assert!(matches!(
            CrossRate::compose(
                vec![
                    CrossRateLeg {
                        record: second,
                        direction: FxLegDirection::Forward
                    },
                    CrossRateLeg {
                        record: first,
                        direction: FxLegDirection::Forward
                    },
                ],
                cut(27),
                ClaimRef::from_digest(digest(8)),
                law()
            ),
            Err(MoneyFault::RateDirectionMismatch)
        ));
    }

    #[test]
    fn late_leg_refused() {
        eprintln!(
            "checking publication, delivery and observation dates independently against the information cut"
        );
        for change in 0..3 {
            let mut late = witness(27, "CAD-per-MXN");
            match change {
                0 => late.published_at = UtcMillis::new(cut(27).get() + 1),
                1 => late.available_at = UtcMillis::new(cut(27).get() + 1),
                _ => late.observation_date = date(28),
            }
            assert_eq!(
                late.validate(),
                Err(MoneyFault::MissingRate),
                "late evidence dimension {change}"
            );
        }
        let mut later_cut = witness(27, "CAD-per-MXN");
        later_cut.information_cut = UtcMillis::new(cut(27).get() + 1000);
        later_cut.published_at = UtcMillis::new(cut(27).get() + 1);
        later_cut.available_at = later_cut.published_at;
        let first = record(
            Currency::Usd,
            Currency::Cad,
            135,
            100,
            witness(27, "CAD-per-USD"),
        );
        let late = record(Currency::Mxn, Currency::Cad, 75, 1000, later_cut);
        assert_eq!(
            CrossRate::compose(
                vec![
                    CrossRateLeg {
                        record: first,
                        direction: FxLegDirection::Forward
                    },
                    CrossRateLeg {
                        record: late,
                        direction: FxLegDirection::Inverse
                    },
                ],
                cut(27),
                ClaimRef::from_digest(digest(8)),
                law()
            ),
            Err(MoneyFault::MissingRate)
        );
    }

    #[test]
    fn fix_roles() {
        eprintln!(
            "checking an explicit registered payment selection chooses only the exact DOF field and date"
        );
        // Synthetic values. The policy fixture supplies the previous banking
        // day; this arithmetic module does not infer weekends or legal rules.
        let mut candidates = Vec::new();
        for (field, observation_day, value) in
            [("FIX", 25, 18), ("DOF", 26, 19), ("para_pagos", 27, 20)]
        {
            let mut selected = witness(observation_day, field);
            selected.source_series = "fixture-Banxico-table".into();
            selected.applies_from = date(27);
            selected.applies_until = date(28);
            selected.information_cut = cut(27);
            candidates.push(record(Currency::Usd, Currency::Mxn, value, 1, selected));
        }
        let request = FxSelectionRequest {
            from: Currency::Usd,
            to: Currency::Mxn,
            observation_date: date(26),
            applies_on: date(27),
            rate_kind: FxRateKind::DailyReference,
            purpose: digest(3),
            principal_cut: EvidenceCutId::from_digest(digest(6)),
            source_series: "fixture-Banxico-table".into(),
            source_field: "DOF".into(),
            information_cut: cut(27),
        };
        assert_eq!(select_rate(&candidates, &request).unwrap().numerator(), 19);
        candidates.reverse();
        assert_eq!(select_rate(&candidates, &request).unwrap().numerator(), 19);
        let wrong_day = FxSelectionRequest {
            observation_date: date(27),
            ..request.clone()
        };
        assert_eq!(
            select_rate(&candidates, &wrong_day),
            Err(MoneyFault::MissingRate)
        );
        let wrong_purpose = FxSelectionRequest {
            purpose: digest(99),
            ..request.clone()
        };
        assert_eq!(
            select_rate(&candidates, &wrong_purpose),
            Err(MoneyFault::MissingRate)
        );
        let end = FxSelectionRequest {
            applies_on: date(28),
            ..request.clone()
        };
        assert_eq!(select_rate(&candidates, &end), Err(MoneyFault::MissingRate));
        let mut late = witness(26, "DOF");
        late.information_cut = cut(27);
        late.published_at = UtcMillis::new(cut(27).get() + 1);
        assert_eq!(late.validate(), Err(MoneyFault::MissingRate));
    }

    #[test]
    fn missing_rate() {
        eprintln!(
            "checking a sealed world never carries the prior day's rate forward or selects conflicting rows"
        );
        let quote = rate(Currency::Usd, Currency::Cad, 135, 100);
        let quotes = [quote];
        assert_eq!(
            daily_rate(&quotes, date(27), Currency::Usd, Currency::Cad),
            Ok(&quote)
        );
        assert_eq!(
            daily_rate(&quotes, date(28), Currency::Usd, Currency::Cad),
            Err(MoneyFault::MissingRate)
        );
        assert_eq!(
            daily_rate(&quotes, date(27), Currency::Usd, Currency::Mxn),
            Err(MoneyFault::MissingRate)
        );
        let conflicting = [quote, rate(Currency::Usd, Currency::Cad, 136, 100)];
        assert_eq!(
            daily_rate(&conflicting, date(27), Currency::Usd, Currency::Cad),
            Err(MoneyFault::MissingRate)
        );
        assert_eq!(
            daily_rate(&[], date(27), Currency::Usd, Currency::Cad),
            Err(MoneyFault::MissingRate)
        );
    }

    #[test]
    fn selection_witness_cannot_change_without_rebinding() {
        eprintln!(
            "checking source/field/release/admission/cut fields participate in the rate selection address"
        );
        let selected = witness(27, "CAD-per-USD");
        let rate = FxRate::new(
            Currency::Usd,
            Currency::Cad,
            135,
            100,
            date(27),
            FxRateKind::DailyReference,
            ClaimRef::from_digest(digest(1)),
            law(),
            selected.digest(),
        )
        .unwrap();
        let good = FxRateRecord::new(rate, selected.clone()).unwrap();
        assert_eq!(
            serde_json::from_str::<FxRateRecord>(&serde_json::to_string(&good).unwrap()).unwrap(),
            good
        );
        for change in 0..6 {
            let mut changed = selected.clone();
            match change {
                0 => changed.source_series.push_str("-different"),
                1 => changed.source_field.push_str("-different"),
                2 => changed.source_release = digest(99),
                3 => changed.admission = digest(99),
                4 => changed.information_cut = UtcMillis::new(cut(27).get() + 1),
                _ => changed.purpose = digest(99),
            }
            assert_ne!(changed.digest(), selected.digest());
            assert_eq!(
                FxRateRecord::new(rate, changed),
                Err(MoneyFault::MissingRate)
            );
        }
    }
}

#[test]
fn translation_preserves_representable_full_width_products() {
    eprintln!(
        "checking 256-bit intermediate products with representable rounded money and exact residuals"
    );
    let denominator = u128::MAX - 1;
    for amount in [3_i128, -3] {
        let quote = rate(Currency::Usd, Currency::Cad, u128::MAX - 2, denominator);
        let (output, receipt) = translate(amount, &quote, Rounding::HalfEven);
        assert_eq!(output.minor(), amount);
        assert_eq!(
            receipt.residual().value(),
            Rational::new(-amount, denominator).unwrap()
        );
        assert_eq!(receipt.verify(&quote), Ok(()));
    }

    // The product needs almost all 256 bits. Its exact rounded value still fits
    // i128, and the negative residual is independently x / (2^128 - 1).
    let quote = rate(Currency::Usd, Currency::Cad, u128::MAX - 1, u128::MAX);
    for amount in [i128::MAX, -i128::MAX] {
        let (output, receipt) = translate(amount, &quote, Rounding::HalfEven);
        assert_eq!(output.minor(), amount);
        assert_eq!(
            receipt.residual().value(),
            Rational::new(-amount, u128::MAX).unwrap()
        );
        assert_eq!(receipt.verify(&quote), Ok(()));
    }
    let (output, receipt) = translate(i128::MIN, &quote, Rounding::HalfEven);
    assert_eq!(output.minor(), i128::MIN + 1);
    assert_eq!(
        receipt.residual().value(),
        Rational::new(-i128::MAX, u128::MAX).unwrap()
    );

    // Widening must not turn a genuinely unrepresentable output into success.
    let too_large = rate(Currency::Usd, Currency::Cad, u128::MAX, u128::MAX - 2);
    assert_eq!(
        ExactMonetaryArithmetic.translate(
            Money::new(i128::MAX, Currency::Usd),
            &too_large,
            policy(Rounding::HalfEven),
        ),
        Err(MoneyFault::Overflow),
    );
}

#[test]
fn equal_wallclock_cuts_do_not_share_principal_eligibility() {
    eprintln!(
        "checking two principal cuts at one clock instant select distinct rate and receipt identities"
    );
    let original = witness(27, "CAD-per-USD");
    let mut other_principal = original.clone();
    other_principal.principal_cut = EvidenceCutId::from_digest(digest(99));
    assert_eq!(original.information_cut, other_principal.information_cut);
    assert_eq!(original.available_at, other_principal.available_at);
    assert_ne!(original.digest(), other_principal.digest());
    assert!(
        original
            .canonical_bytes()
            .starts_with(b"frr:fx-selection:v2\0")
    );
    let first = record(Currency::Usd, Currency::Cad, 135, 100, original.clone());
    let second = record(
        Currency::Usd,
        Currency::Cad,
        135,
        100,
        other_principal.clone(),
    );
    assert_ne!(first.rate().digest(), second.rate().digest());
    let (_, first_receipt) = translate(100, first.rate(), Rounding::ExactRequired);
    let (_, second_receipt) = translate(100, second.rate(), Rounding::ExactRequired);
    assert_eq!(first_receipt.output(), second_receipt.output());
    assert_ne!(first_receipt.rate(), second_receipt.rate());
    assert_eq!(first_receipt.verify(first.rate()), Ok(()));
    assert_eq!(
        first_receipt.verify(second.rate()),
        Err(FxVerificationFault::WrongRate)
    );

    let request = FxSelectionRequest {
        from: Currency::Usd,
        to: Currency::Cad,
        observation_date: date(27),
        applies_on: date(27),
        rate_kind: FxRateKind::DailyReference,
        purpose: original.purpose,
        principal_cut: original.principal_cut,
        source_series: original.source_series.clone(),
        source_field: original.source_field.clone(),
        information_cut: original.information_cut,
    };
    let other_only = [second.clone()];
    assert_eq!(
        select_rate(&other_only, &request),
        Err(MoneyFault::MissingRate)
    );
    let both = [second.clone(), first.clone()];
    assert_eq!(select_rate(&both, &request), Ok(first.rate()));
    let other_request = FxSelectionRequest {
        principal_cut: other_principal.principal_cut,
        ..request
    };
    assert_eq!(select_rate(&both, &other_request), Ok(second.rate()));
    assert_eq!(
        FxRateRecord::new(*first.rate(), other_principal),
        Err(MoneyFault::MissingRate)
    );

    // Old unbound witness JSON is not silently assigned a default principal.
    let mut unbound = serde_json::to_value(&first).unwrap();
    unbound["witness"]
        .as_object_mut()
        .unwrap()
        .remove("principal_cut");
    assert!(serde_json::from_value::<FxRateRecord>(unbound).is_err());
}

#[test]
fn cross_rate_refuses_mixed_purpose_or_principal_cut() {
    eprintln!(
        "checking every cross-rate leg belongs to the same purpose and principal evidence cut"
    );
    let first = record(
        Currency::Usd,
        Currency::Cad,
        135,
        100,
        witness(27, "CAD-per-USD"),
    );
    for changed_field in ["purpose", "principal_cut"] {
        let mut incompatible = witness(27, "CAD-per-MXN");
        match changed_field {
            "purpose" => incompatible.purpose = digest(88),
            _ => incompatible.principal_cut = EvidenceCutId::from_digest(digest(88)),
        }
        let second = record(Currency::Mxn, Currency::Cad, 75, 1000, incompatible);
        assert_eq!(
            CrossRate::compose(
                vec![
                    CrossRateLeg {
                        record: first.clone(),
                        direction: FxLegDirection::Forward
                    },
                    CrossRateLeg {
                        record: second,
                        direction: FxLegDirection::Inverse
                    },
                ],
                cut(27),
                ClaimRef::from_digest(digest(8)),
                law(),
            ),
            Err(MoneyFault::MissingRate),
            "cross-rate admitted incompatible {changed_field}",
        );
    }

    let second = record(
        Currency::Mxn,
        Currency::Cad,
        75,
        1000,
        witness(27, "CAD-per-MXN"),
    );
    let control = CrossRate::compose(
        vec![
            CrossRateLeg {
                record: first,
                direction: FxLegDirection::Forward,
            },
            CrossRateLeg {
                record: second,
                direction: FxLegDirection::Inverse,
            },
        ],
        cut(27),
        ClaimRef::from_digest(digest(8)),
        law(),
    )
    .unwrap();
    assert_eq!(control.rate().numerator(), 18);
    assert_eq!(control.rate().denominator().get(), 1);
}
