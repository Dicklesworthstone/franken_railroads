//! BD-0082.1, OR2-20. Exercise the same types as the model and the books.
use frr_core::{
    Digest,
    ids::{ClaimRef, EvidenceCutId},
    money::{
        Currency, FxRate, FxRateKind, FxRateRecord, FxSelectionWitness, MoneyFault, daily_rate,
    },
    quantity::ConversionLawId,
    time::CivilDate,
};
use frr_gen::card::{FxPathCard, FxPathSeries};

const USD: Currency = Currency::Usd;
const CAD: Currency = Currency::Cad;
const LAW: ConversionLawId = ConversionLawId::from_registered(7);
const BOOKS: [(Currency, Currency, ConversionLawId); 1] = [(USD, CAD, LAW)];

fn first() -> CivilDate {
    CivilDate::new(2024, 2, 28).unwrap()
}

fn witness(day: CivilDate, source: ClaimRef) -> FxSelectionWitness {
    let start = day.start_of_day().unwrap();
    FxSelectionWitness {
        purpose: Digest::hash(b"fixture settlement"),
        principal_cut: EvidenceCutId::from_digest(Digest::hash(b"fixture day book")),
        source_series: "synthetic USD-CAD".into(),
        source_field: "daily".into(),
        source_release: source.digest(),
        admission: Digest::hash(b"fixture law 7"),
        observation_date: day,
        applies_from: day,
        applies_until: day.checked_add_days(1).unwrap(),
        published_at: start,
        available_at: start,
        information_cut: start,
        source_scale: USD.minor_unit_scale(),
        target_scale: CAD.minor_unit_scale(),
    }
}

fn quote(i: u8, source: ClaimRef) -> FxRate {
    let day = first().checked_add_days(i64::from(i)).unwrap();
    FxRate::new(
        USD,
        CAD,
        131 + u128::from(i),
        100,
        day,
        FxRateKind::DailyReference,
        source,
        LAW,
        witness(day, source).digest(),
    )
    .unwrap()
}

fn fixture(days: &[u8]) -> FxPathCard {
    let prices = |source| FxPathCard {
        series: vec![FxPathSeries {
            from: USD,
            to: CAD,
            law: LAW,
            rates: days.iter().map(|&i| quote(i, source)).collect(),
        }],
    };
    let observed = prices(ClaimRef::from_digest(Digest::hash(b"unbound observations")));
    prices(observed.source_claim())
}

#[test]
fn fx_path_types_round_trip() {
    let card = fixture(&[0, 1, 2]);
    let digest = card.validate(first(), 3, &BOOKS).unwrap();
    let bytes = serde_json::to_vec(&card).unwrap();
    let decoded: FxPathCard = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(decoded, card);
    assert_eq!(decoded.validate(first(), 3, &BOOKS), Ok(digest));
    let evidence = decoded.source_claim();
    for day in [
        first(),
        CivilDate::new(2024, 2, 29).unwrap(),
        CivilDate::new(2024, 3, 1).unwrap(),
    ] {
        let q = *daily_rate(&decoded.series[0].rates, day, USD, CAD).unwrap();
        assert_eq!(q.rate_kind(), FxRateKind::DailyReference);
        assert_eq!(q.evidence(), evidence);
        assert_eq!(q.conversion_law(), LAW);
        FxRateRecord::new(q, witness(day, evidence)).unwrap();
    }
    let mut bad = serde_json::to_value(card).unwrap();
    bad["series"][0]["rates"][0]["denominator"] = "0".into();
    assert!(serde_json::from_value::<FxPathCard>(bad).is_err());
    eprintln!("USD-CAD Feb 28 through Mar 1, three exact daily selections and card {digest}");
}

#[test]
fn fx_series_one_rate_per_day() {
    // Recompute the evidence after each plant. A stale content address must
    // not be the only reason an ambiguous or incomplete path is rejected.
    for days in [
        &[0, 2][..],
        &[0, 1, 1, 2],
        &[0, 1, 1],
        &[0, 2, 1],
        &[1, 2, 3],
    ] {
        let card = fixture(days);
        assert_eq!(
            card.validate(first(), 3, &BOOKS),
            Err(MoneyFault::MissingRate),
            "{days:?}"
        );
    }
    let card = fixture(&[0, 1, 2]);
    let other = ConversionLawId::from_registered(8);
    assert!(card.validate(first(), 3, &[(USD, CAD, other)]).is_err());
    assert!(card.validate(first(), 3, &[(CAD, USD, LAW)]).is_err());
    assert!(card.validate(first(), 3, &[]).is_err());
    let mut duplicate = card.clone();
    duplicate.series.extend(card.series.clone());
    assert!(duplicate.validate(first(), 3, &[BOOKS[0]; 2]).is_err());
    let q = card.series[0].rates[0];
    let daily = FxRateKind::DailyReference;
    let source = q.evidence();
    for (from, to, law, kind, claim) in [
        (CAD, USD, LAW, daily, source),
        (USD, CAD, other, daily, source),
        (USD, CAD, LAW, FxRateKind::PeriodEnd, source),
        (USD, CAD, LAW, daily, fixture(&[0, 1, 3]).source_claim()),
    ] {
        let mut altered = card.clone();
        altered.series[0].rates[0] = FxRate::new(
            from,
            to,
            q.numerator(),
            q.denominator().get(),
            first(),
            kind,
            claim,
            law,
            q.selection(),
        )
        .unwrap();
        assert!(altered.validate(first(), 3, &BOOKS).is_err(), "{altered:?}");
    }
    eprintln!("Rejected gaps, repeated dates, reordered days, wrong books, law, kind and evidence");
}

#[test]
fn fx_types_single_declaration() {
    use std::{
        fs,
        path::{Path, PathBuf},
    };
    use syn::visit::Visit;
    const OWNERS: [(&str, &str); 6] = [
        ("FxPathCard", "crates/frr-gen/src/card.rs"),
        ("FxPathSeries", "crates/frr-gen/src/card.rs"),
        ("Currency", "crates/frr-core/src/money.rs"),
        ("FxRate", "crates/frr-core/src/money.rs"),
        ("FxRateKind", "crates/frr-core/src/money.rs"),
        ("ConversionLawId", "crates/frr-core/src/quantity.rs"),
    ];
    struct Declarations<'a>(&'a Path, &'a mut [usize; 6]);
    impl<'ast> Visit<'ast> for Declarations<'_> {
        fn visit_item(&mut self, item: &'ast syn::Item) {
            let ident = match item {
                syn::Item::Struct(t) => Some(&t.ident),
                syn::Item::Enum(t) => Some(&t.ident),
                syn::Item::Union(t) => Some(&t.ident),
                syn::Item::Type(t) => Some(&t.ident),
                syn::Item::Trait(t) => Some(&t.ident),
                _ => None,
            };
            if let Some(id) = ident {
                for (i, (name, home)) in OWNERS.iter().enumerate() {
                    if id == *name {
                        assert!(
                            self.0.ends_with(*home),
                            "second home for {name} at {:?}",
                            self.0
                        );
                        self.1[i] += 1;
                    }
                }
            }
            syn::visit::visit_item(self, item);
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest: toml::Value =
        toml::from_str(&fs::read_to_string(root.join("Cargo.toml")).unwrap()).unwrap();
    let mut pending: Vec<PathBuf> = manifest["workspace"]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| root.join(m.as_str().unwrap()).join("src"))
        .collect();
    let mut counts = [0; 6];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let s = fs::read_to_string(&path).unwrap();
                if OWNERS.iter().any(|(name, _)| s.contains(*name)) {
                    let ast =
                        syn::parse_file(&s).unwrap_or_else(|e| panic!("{} {e}", path.display()));
                    Declarations(&path, &mut counts).visit_file(&ast);
                }
            }
        }
    }
    assert_eq!(counts, [1; 6], "{OWNERS:?}");
    eprintln!("Single declarations across workspace sources {OWNERS:?}");
}
