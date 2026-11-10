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

#[cfg(test)]
mod tests {
    /// The workspace builds and its test runner works.
    #[test]
    fn workspace_builds_and_tests_run() {
        assert_eq!(u32::from(true), 1);
    }
}
