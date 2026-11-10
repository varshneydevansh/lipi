// SPDX-License-Identifier: MPL-2.0
//! Unicode normalisation: one spelling in code points for each visible text.
//!
//! Why it exists: the same word can be stored as different code points.
//!                क़ is U+0958, or U+0915 followed by the nukta U+093C. Two
//!                correct readers of one page would then hash differently.
//! Invariants:    output depends only on the input and the pinned tables.
//! Units:         `_cp` for code points held as `u32`.
//! Determinism:   integer-only; table lookups and a stable sort.
//! Limits:        output is allocated in proportion to the input.
//! Spec:          Unicode Standard Annex #15; Unicode Standard section 3.12
//!                (Hangul). Tables come from data/unicode/18.0.0.

use crate::tables::{CCC, DECOMP};

// Korean syllables decompose by arithmetic instead of by table.
// The names follow the Unicode Standard, section 3.12.
const HANGUL_S_BASE_CP: u32 = 0xAC00;
const HANGUL_L_BASE_CP: u32 = 0x1100;
const HANGUL_V_BASE_CP: u32 = 0x1161;
const HANGUL_T_BASE_CP: u32 = 0x11A7;
const HANGUL_T_COUNT: u32 = 28;
const HANGUL_N_COUNT: u32 = 588; // V_COUNT (21) * T_COUNT (28)
const HANGUL_S_COUNT: u32 = 11172; // L_COUNT (19) * N_COUNT

/// The canonical combining class of `c`. Zero means a base character
/// (a "starter"); non-zero means a mark that attaches to one.
pub fn combining_class(c: char) -> u8 {
    let cp = u32::from(c);
    CCC.binary_search_by_key(&cp, |entry| entry.0)
        .map_or(0, |idx| CCC[idx].1)
}

/// Convert a code point from our own tables or Hangul arithmetic to `char`.
fn char_from_table_cp(cp: u32) -> char {
    char::from_u32(cp).expect("invariant: table entries are valid code points")
}

/// The Hangul jamo at `offset` from `base_cp`.
fn hangul_jamo(base_cp: u32, offset: u32) -> char {
    let cp = base_cp
        .checked_add(offset)
        .expect("invariant: Hangul offsets are below 11172");
    char_from_table_cp(cp)
}

/// Append the full canonical decomposition of `c` to `out`.
///
/// One table step gives one or two characters, and each may decompose
/// again, so this recurses. The depth is at most four.
fn decompose_into(c: char, out: &mut Vec<char>) {
    let cp = u32::from(c);

    if let Some(s_idx) = cp
        .checked_sub(HANGUL_S_BASE_CP)
        .filter(|&s_idx| s_idx < HANGUL_S_COUNT)
    {
        let t_idx = s_idx % HANGUL_T_COUNT;
        out.push(hangul_jamo(HANGUL_L_BASE_CP, s_idx / HANGUL_N_COUNT));
        out.push(hangul_jamo(
            HANGUL_V_BASE_CP,
            (s_idx % HANGUL_N_COUNT) / HANGUL_T_COUNT,
        ));
        if t_idx != 0 {
            out.push(hangul_jamo(HANGUL_T_BASE_CP, t_idx));
        }
        return;
    }

    match DECOMP.binary_search_by_key(&cp, |entry| entry.0) {
        Err(_) => out.push(c),
        Ok(idx) => {
            let (_, first_cp, second_cp) = DECOMP[idx];
            decompose_into(char_from_table_cp(first_cp), out);
            if second_cp != 0 {
                decompose_into(char_from_table_cp(second_cp), out);
            }
        }
    }
}

/// Put each run of marks into ascending order of combining class.
///
/// The sort is stable: marks of the same class keep their order, because
/// that order can change how the text looks.
fn reorder_marks(chars: &mut [char]) {
    for run in chars.chunk_by_mut(|a, b| combining_class(*a) != 0 && combining_class(*b) != 0) {
        run.sort_by_key(|c| combining_class(*c));
    }
}

/// The fully decomposed form (NFD) of `s`.
pub fn to_nfd(s: &str) -> String {
    let mut chars: Vec<char> = Vec::with_capacity(s.len());
    for c in s.chars() {
        decompose_into(c, &mut chars);
    }
    reorder_marks(&mut chars);
    chars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combining_class_of_base_and_marks() {
        assert_eq!(combining_class('क'), 0);
        assert_eq!(combining_class('\u{093C}'), 7); // nukta
        assert_eq!(combining_class('\u{094D}'), 9); // virama
        assert_eq!(combining_class('\u{0301}'), 230); // acute accent
    }

    #[test]
    fn nfd_splits_devanagari_qa_into_ka_and_nukta() {
        assert_eq!(to_nfd("\u{0958}"), "\u{0915}\u{093C}");
    }

    #[test]
    fn nfd_leaves_plain_hindi_unchanged() {
        assert_eq!(to_nfd("न्यायालय"), "न्यायालय");
    }

    #[test]
    fn nfd_sorts_marks_by_class() {
        // acute (class 230) typed before dot-below (class 220): they swap.
        assert_eq!(to_nfd("a\u{0301}\u{0323}"), "a\u{0323}\u{0301}");
    }

    #[test]
    fn nfd_decomposes_hangul_by_arithmetic() {
        assert_eq!(to_nfd("\u{D55C}"), "\u{1112}\u{1161}\u{11AB}"); // 한
    }
}
