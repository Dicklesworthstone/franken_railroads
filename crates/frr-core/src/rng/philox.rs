// frr-lift: LIFT-PHILOX-1
// upstream-repo: https://github.com/Dicklesworthstone/frankensim
// upstream-commit: fa79f7eb0550e5c0a3af63df5df5819113806056
// upstream-path: crates/fs-rand/src/philox.rs
// upstream-sha256: sha256:2cb5bbfe21d6bf5438283476ed82fd291c7461d888f5877ba221d7254c13b4e3
// upstream-lines: 1-40, 110-143
// licence: LICENSE (MIT with OpenAI/Anthropic Rider)
// lift-date: 2026-11-30
// modifications: Scalar function and Random123 KAT only; KAT name and log suite changed; arithmetic unchanged.
// independent-tests: rng::packing_known_answer, rng::packing_high_half_toggles, rng::philox::tests::philox_random123_kat

//! Philox4x32-10 (Random123 lineage): a COUNTER-BASED generator — the output
//! is a pure function of (key, counter), so parallel streams keyed by
//! LOGICAL work identity are reproducible regardless of which worker runs
//! which tile (Decalogue P2's RNG pillar, plan §6.7). Pure integer
//! arithmetic: bit-identical on every target by construction.

/// Philox 32-bit multipliers (Random123).
const M0: u32 = 0xD251_1F53;
const M1: u32 = 0xCD9E_8D57;
/// Weyl key-schedule increments (golden-ratio / sqrt(3)−1 fractions).
const W0: u32 = 0x9E37_79B9;
const W1: u32 = 0xBB67_AE85;

#[inline]
fn mulhilo(a: u32, b: u32) -> (u32, u32) {
    let wide = u64::from(a) * u64::from(b);
    ((wide >> 32) as u32, wide as u32)
}

/// One Philox round.
#[inline]
fn round(ctr: [u32; 4], key: [u32; 2]) -> [u32; 4] {
    let (hi0, lo0) = mulhilo(M0, ctr[0]);
    let (hi1, lo1) = mulhilo(M1, ctr[2]);
    [hi1 ^ ctr[1] ^ key[0], lo1, hi0 ^ ctr[3] ^ key[1], lo0]
}

/// The full 10-round Philox4x32 block function: 128-bit counter + 64-bit key
/// → 128 output bits.
#[must_use]
pub fn philox4x32_10(mut ctr: [u32; 4], mut key: [u32; 2]) -> [u32; 4] {
    for i in 0..10 {
        if i > 0 {
            key[0] = key[0].wrapping_add(W0);
            key[1] = key[1].wrapping_add(W1);
        }
        ctr = round(ctr, key);
    }
    ctr
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Known-answer tests from the Random123 distribution's kat_vectors
    /// (philox4x32, 10 rounds). These pin the EXACT semantics: any deviation
    /// in round structure, key schedule, or word order fails here.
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
                // π digits as counter and key (the classic Random123 case).
                [0x243f_6a88, 0x85a3_08d3, 0x1319_8a2e, 0x0370_7344],
                [0xa409_3822, 0x299f_31d0],
                [0xd16c_fe09, 0x94fd_cceb, 0x5001_e420, 0x2412_6ea1],
            ),
        ];
        for (i, (ctr, key, want)) in cases.iter().enumerate() {
            let got = philox4x32_10(*ctr, *key);
            assert_eq!(
                got, *want,
                "KAT {i}: philox4x32-10({ctr:08x?}, {key:08x?}) = {got:08x?}, want {want:08x?}"
            );
        }
        println!(
            "{{\"suite\":\"frr-core\",\"case\":\"philox-kat\",\"verdict\":\"pass\",\"detail\":\"3 Random123 vectors\"}}"
        );
    }
}
