// SPDX-License-Identifier: MPL-2.0
//! The shared core: text, numbers, integer maths, hashes and receipts.
//!
//! Why it exists: Shruti and aKriti need the same primitives, and neither may
//!                depend on the other.
//! Invariants:    every public function gives the same bytes on every machine.
//! Units:         none yet; each module lists its own.
//! Determinism:   integer-only; no clocks, no randomness, no map iteration order.
//! Limits:        none yet; each module names its maximum input.
//! Spec:          CONSTITUTION.md Art. 9; docs/decisions/0001-repository-shape.md.

pub mod normalize;

// Outside tests nothing reads the COMP table until the next commit.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "COMP is first used by to_nfc in the next commit")
)]
mod tables;

pub use tables::UNICODE_VERSION;

#[cfg(test)]
mod tests {
    use super::tables::{CCC, COMP, DECOMP};

    /// Binary search needs each table sorted with no repeated key.
    #[test]
    fn tables_are_sorted_by_key() {
        assert!(CCC.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(DECOMP.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(COMP.windows(2).all(|w| (w[0].0, w[0].1) < (w[1].0, w[1].1)));
    }

    /// क़ (U+0958) splits into क + nukta but is excluded from recomposition.
    #[test]
    fn devanagari_qa_decomposes_and_never_recomposes() {
        assert!(DECOMP.contains(&(0x0958, 0x0915, 0x093C)));
        assert!(!COMP.iter().any(|e| e.2 == 0x0958));
    }

    /// é (U+00E9) is an ordinary pair: it splits and recomposes.
    #[test]
    fn latin_e_acute_decomposes_and_recomposes() {
        assert!(DECOMP.contains(&(0x00E9, 0x0065, 0x0301)));
        assert!(COMP.contains(&(0x0065, 0x0301, 0x00E9)));
    }
}
