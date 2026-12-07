// SPDX-License-Identifier: Apache-2.0
//! Runs Unicode's official normalisation tests against our implementation.
//!
//! Each data line has five columns: `source; NFC; NFD; NFKC; NFKD`.
//! Unicode Standard Annex #15 states which equalities must hold.

use lipi_core::normalize::{to_nfc, to_nfd};

const CONFORMANCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/unicode/18.0.0/NormalizationTest.txt"
));

/// One test line as its five columns of text.
fn parse_line(line: &str) -> Option<[String; 5]> {
    let data = line.split('#').next()?.trim();
    if data.is_empty() || data.starts_with('@') {
        return None;
    }
    let mut columns = data.split(';').map(|column| {
        column
            .split_whitespace()
            .map(|hex| {
                let cp = u32::from_str_radix(hex, 16).expect("column holds hex code points");
                char::from_u32(cp).expect("test data holds valid code points")
            })
            .collect::<String>()
    });
    Some(std::array::from_fn(|_| {
        columns.next().expect("a data line has five columns")
    }))
}

#[test]
fn nfd_matches_every_conformance_line() {
    let mut line_count = 0_u32;
    for line in CONFORMANCE.lines() {
        let Some([c1, c2, c3, c4, c5]) = parse_line(line) else {
            continue;
        };
        // c3 == NFD(c1) == NFD(c2) == NFD(c3);  c5 == NFD(c4) == NFD(c5)
        assert_eq!(to_nfd(&c1), c3, "NFD(c1) on: {line}");
        assert_eq!(to_nfd(&c2), c3, "NFD(c2) on: {line}");
        assert_eq!(to_nfd(&c3), c3, "NFD(c3) on: {line}");
        assert_eq!(to_nfd(&c4), c5, "NFD(c4) on: {line}");
        assert_eq!(to_nfd(&c5), c5, "NFD(c5) on: {line}");
        line_count += 1;
    }
    assert!(line_count > 19_000, "only {line_count} lines were tested");
}

#[test]
fn nfc_matches_every_conformance_line() {
    let mut line_count = 0_u32;
    for line in CONFORMANCE.lines() {
        let Some([c1, c2, c3, c4, c5]) = parse_line(line) else {
            continue;
        };
        // c2 == NFC(c1) == NFC(c2) == NFC(c3);  c4 == NFC(c4) == NFC(c5)
        assert_eq!(to_nfc(&c1), c2, "NFC(c1) on: {line}");
        assert_eq!(to_nfc(&c2), c2, "NFC(c2) on: {line}");
        assert_eq!(to_nfc(&c3), c2, "NFC(c3) on: {line}");
        assert_eq!(to_nfc(&c4), c4, "NFC(c4) on: {line}");
        assert_eq!(to_nfc(&c5), c4, "NFC(c5) on: {line}");
        line_count += 1;
    }
    assert!(line_count > 19_000, "only {line_count} lines were tested");
}
