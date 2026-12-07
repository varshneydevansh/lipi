// SPDX-License-Identifier: Apache-2.0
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

use crate::tables::{CCC, COMP, DECOMP};

// Korean syllables decompose by arithmetic instead of by table.
// The names follow the Unicode Standard, section 3.12.
const HANGUL_S_BASE_CP: u32 = 0xAC00;
const HANGUL_L_BASE_CP: u32 = 0x1100;
const HANGUL_V_BASE_CP: u32 = 0x1161;
const HANGUL_T_BASE_CP: u32 = 0x11A7;
const HANGUL_L_COUNT: u32 = 19;
const HANGUL_V_COUNT: u32 = 21;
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

/// The position of `cp` in the block of `count` code points starting at
/// `base_cp`, or `None` when it lies outside the block.
fn idx_in_block(cp: u32, base_cp: u32, count: u32) -> Option<u32> {
    cp.checked_sub(base_cp).filter(|&idx| idx < count)
}

/// Append the full canonical decomposition of `c` to `out`.
///
/// One table step gives one or two characters, and each may decompose
/// again, so this recurses. The depth is at most four.
fn decompose_into(c: char, out: &mut Vec<char>) {
    let cp = u32::from(c);

    if let Some(s_idx) = idx_in_block(cp, HANGUL_S_BASE_CP, HANGUL_S_COUNT) {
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

/// The Korean syllable made by `first_cp` followed by `second_cp`, if any:
/// a leading consonant and a vowel, or such a syllable and a final consonant.
fn compose_hangul(first_cp: u32, second_cp: u32) -> Option<u32> {
    if let (Some(l_idx), Some(v_idx)) = (
        idx_in_block(first_cp, HANGUL_L_BASE_CP, HANGUL_L_COUNT),
        idx_in_block(second_cp, HANGUL_V_BASE_CP, HANGUL_V_COUNT),
    ) {
        return l_idx
            .checked_mul(HANGUL_V_COUNT)?
            .checked_add(v_idx)?
            .checked_mul(HANGUL_T_COUNT)?
            .checked_add(HANGUL_S_BASE_CP);
    }
    let s_idx = idx_in_block(first_cp, HANGUL_S_BASE_CP, HANGUL_S_COUNT)?;
    let t_idx = idx_in_block(second_cp, HANGUL_T_BASE_CP, HANGUL_T_COUNT)?;
    if s_idx % HANGUL_T_COUNT == 0 && t_idx != 0 {
        first_cp.checked_add(t_idx)
    } else {
        None
    }
}

/// The single character that `first` followed by `second` composes to.
fn compose_pair(first: char, second: char) -> Option<char> {
    let (first_cp, second_cp) = (u32::from(first), u32::from(second));
    let composed_cp = compose_hangul(first_cp, second_cp).or_else(|| {
        COMP.binary_search_by_key(&(first_cp, second_cp), |entry| (entry.0, entry.1))
            .ok()
            .map(|idx| COMP[idx].2)
    })?;
    Some(char_from_table_cp(composed_cp))
}

/// Recompose decomposed, reordered text (Annex #15, "Canonical Composition").
///
/// Walk left to right, remembering the last starter. A character joins that
/// starter when a composite exists and nothing stands between them that
/// blocks it. A mark is blocked by an earlier mark of the same or a higher
/// class; a starter is blocked by any mark at all.
fn compose(chars: &[char]) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(chars.len());
    let mut starter_idx: Option<usize> = None;
    let mut last_class: u8 = 0;

    for &c in chars {
        let class = combining_class(c);
        if let Some(idx) = starter_idx {
            let is_adjacent = out.len().checked_sub(1) == Some(idx);
            let is_blocked = !is_adjacent && last_class >= class;
            if !is_blocked && let Some(composed) = compose_pair(out[idx], c) {
                out[idx] = composed;
                continue;
            }
        }
        if class == 0 {
            starter_idx = Some(out.len());
        }
        last_class = class;
        out.push(c);
    }
    out
}

/// The normal form (NFC) of `s`: decompose, reorder, then recompose.
///
/// NFC does not mean "fewest code points". Some characters, including the
/// Devanagari nukta letters U+0958 to U+095F, are excluded from
/// recomposition, so their normal form is the two-character spelling.
pub fn to_nfc(s: &str) -> String {
    let mut chars: Vec<char> = Vec::with_capacity(s.len());
    for c in s.chars() {
        decompose_into(c, &mut chars);
    }
    reorder_marks(&mut chars);
    compose(&chars).into_iter().collect()
}

/// True when `s` is already in normal form.
///
/// This normalises and compares, which is simple and exact. A faster
/// check that avoids allocating is a later optimisation.
pub fn is_nfc(s: &str) -> bool {
    to_nfc(s) == s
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
    fn nfc_of_devanagari_qa_is_the_two_character_form() {
        assert_eq!(to_nfc("\u{0958}"), "\u{0915}\u{093C}");
        assert!(!is_nfc("\u{0958}"));
        assert!(is_nfc("\u{0915}\u{093C}"));
    }

    #[test]
    fn nfc_recomposes_an_ordinary_pair() {
        assert_eq!(to_nfc("e\u{0301}"), "\u{00E9}");
    }

    #[test]
    fn nfc_composes_past_a_mark_of_lower_class() {
        // a + dot-below (220) + acute (230): acute still reaches the a.
        assert_eq!(to_nfc("a\u{0323}\u{0301}"), "\u{1EA1}\u{0301}");
    }

    #[test]
    fn nfc_recomposes_hangul_by_arithmetic() {
        assert_eq!(to_nfc("\u{1112}\u{1161}\u{11AB}"), "\u{D55C}"); // 한
    }

    #[test]
    fn plain_hindi_is_already_nfc() {
        assert!(is_nfc("न्यायालय"));
    }

    #[test]
    fn nfd_decomposes_hangul_by_arithmetic() {
        assert_eq!(to_nfd("\u{D55C}"), "\u{1112}\u{1161}\u{11AB}"); // 한
    }
}
