//! Inputs and expected results are transcriptions, never candidate output.
//! Compile all four projections together so an absent fixture breaks the build.
use frr_core::ContentHash;
use serde::de::DeserializeOwned;

const SUITE: &str = include_str!("../../../../fixtures/permanent/gauge/epi/MANIFEST.toml");
const BUNDLE: &str = include_str!("../../../../fixtures/permanent/gauge/data.toml");
const FILES: [(&str, &str); 6] = [
    (
        "temporal.toml",
        include_str!("../../../../fixtures/permanent/gauge/epi/temporal.toml"),
    ),
    (
        "wall.toml",
        include_str!("../../../../fixtures/permanent/gauge/epi/wall.toml"),
    ),
    (
        "identity.toml",
        include_str!("../../../../fixtures/permanent/gauge/epi/identity.toml"),
    ),
    (
        "scope.toml",
        include_str!("../../../../fixtures/permanent/gauge/epi/scope.toml"),
    ),
    (
        "expected.toml",
        include_str!("../../../../fixtures/permanent/gauge/epi/expected.toml"),
    ),
    (
        "capture.toml",
        include_str!("../../../../fixtures/permanent/gauge/epi/capture.toml"),
    ),
];

fn digest(text: &str) -> String {
    ContentHash::hash(text.as_bytes()).to_string()
}

pub fn input<T: DeserializeOwned>(name: &str) -> T {
    let manifest: toml::Table = toml::from_str(SUITE).unwrap();
    let (_, text) = FILES.iter().find(|(n, _)| *n == name).unwrap();
    let key = digest(text);
    assert_eq!(
        manifest["files"][name].as_str().unwrap(),
        key,
        "unexpected data for {name}"
    );
    eprintln!("BD-0070 {name} blake3={key}");
    toml::from_str(text).unwrap()
}

pub fn expected() -> toml::Table {
    let bundle: toml::Table = toml::from_str(BUNDLE).unwrap();
    assert_eq!(bundle["inputs"]["blake3"].as_str().unwrap(), digest(SUITE));
    input("expected.toml")
}

pub fn verify() {
    let manifest: toml::Table = toml::from_str(SUITE).unwrap();
    assert_eq!(manifest["schema"].as_integer(), Some(1));
    assert_eq!(manifest["algorithm"].as_str(), Some("blake3"));
    assert_eq!(manifest["files"].as_table().unwrap().len(), FILES.len());
    let capture: toml::Table = input("capture.toml");
    let records = capture["capture"].as_array().unwrap();
    assert_eq!(records.len(), 4);
    for (i, (key, text)) in FILES[..4].iter().enumerate() {
        let row = &records[i];
        assert_eq!(row["id"].as_str().unwrap(), format!("PO-EPI-{}", i + 1));
        assert_eq!(row["inputs_digest"].as_str().unwrap(), digest(text));
        assert_eq!(row["outputs_digest"].as_str().unwrap(), digest(FILES[4].1));
        for field in [
            "oracle",
            "version",
            "platform",
            "command",
            "captured_by",
            "licence",
            "date",
            "candidate_independence",
        ] {
            assert!(
                !row[field].as_str().unwrap().trim().is_empty(),
                "{key} missing {field}"
            );
        }
        let _: toml::Table = input(key);
    }
    let _ = expected();
}
