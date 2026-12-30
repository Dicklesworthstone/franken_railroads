//! The same three inputs used by BD-0082, without a dependency on frr-gen.
//! sl1.rail is the canonical RailProfile of profile-sl1-v1.toml. The world
//! commits the domain-separated digest of that record, not the TOML bytes.
use frr_core::Blake3;
use frr_micro::table::{CardStore, RunTimeTable, load_pinned_table};
use frr_net_schema::RailProfile;
use std::path::Path;

pub const PIN: &str = "0ea3151433b3d71068916bda3464332ef2ea1181e54e05190c41f39a5300bcd7";

pub fn filed_table() -> RunTimeTable {
    let world: toml::Value =
        toml::from_str(include_str!("../../../frr-gen/cards/shortline-v1.toml")).unwrap();
    let cards = ["davis", "tedb", "profile"].map(|name| {
        let role = format!("{name}:sl1-synthetic/v1");
        world["physical"][role.as_str()]
            .as_str()
            .unwrap()
            .parse::<Blake3>()
            .unwrap()
    });
    let profile = include_bytes!("../fixtures/sl1.rail");
    let rail = RailProfile::from_bytes(profile).unwrap();
    let store = CardStore::from([
        (
            cards[0],
            include_bytes!("../../../frr-gen/cards/davis-sl1-v1.toml").to_vec(),
        ),
        (
            cards[1],
            include_bytes!("../../../frr-gen/cards/tedb-sl1-v1.toml").to_vec(),
        ),
        (cards[2], profile.to_vec()),
    ]);
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../artifacts/micro/sl1-t2a")
        .join(format!("{PIN}.bin"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    load_pinned_table(
        &bytes,
        PIN.parse().unwrap(),
        &cards,
        rail.profile_digest(),
        &store,
    )
    .expect("published table and committed physical inputs must agree")
}
