use frr_core::ContentHash;

/// The same digest check protects the raw decoders and the world-level pins.
pub(crate) fn binding_matches(card: &'static str, matches: bool) -> bool {
    if cfg!(feature = "mut-card-digest-skip") && !matches {
        eprintln!("MUTANT_ACTIVATED: mut-card-digest-skip (accepted substituted {card})");
        return true;
    }
    matches
}

/// Versioned parameter cards for the physical topology producer.
/// Route miles measure the spine. Sidings, spurs and terminal leads carry
/// separate positive track lengths in the generated graph.
#[derive(Clone, Copy)]
pub(crate) struct Card {
    pub id: &'static str,
    pub spine_miles: u32,
    pub customers: u32,
    pub siding_every: u32,
}

impl Card {
    pub fn resolve(name: &str) -> Option<Self> {
        match name.strip_prefix("gen:").unwrap_or(name) {
            "shortline-mini/v1" => Some(Self {
                id: "gen:shortline-mini/v1",
                spine_miles: 16,
                customers: 3,
                siding_every: 3,
            }),
            "shortline/v1" => Some(Self {
                id: "gen:shortline/v1",
                spine_miles: 60,
                customers: 12,
                siding_every: 3,
            }),
            _ => None,
        }
    }

    pub fn digest(self) -> ContentHash {
        let mut bytes = b"frr.gen.topology-card.v1\0".to_vec();
        bytes.extend_from_slice(self.id.as_bytes());
        bytes.push(0);
        for value in [self.spine_miles, self.customers, self.siding_every] {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        ContentHash::hash(&bytes)
    }
}
