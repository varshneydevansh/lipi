# Glossary

One home for the words and units this code uses (constitution Art. 4 and Art. 16).
A new term or unit suffix is added here in the commit that first uses it.

## 1. Terms

| Term | Meaning |
|---|---|
| **code point** | one numbered character in Unicode. क is one; क़ can be one or two. |
| **akshara** | the letter-block a Hindi reader sees as one unit: a consonant cluster plus its marks. न्या is one akshara and four code points. |
| **matra** | a vowel sign attached to a consonant, such as ि or ी. |
| **nukta** | the dot below a letter that changes its sound, as in ज़. |
| **virama (halant)** | the mark ् that joins consonants into a cluster. |
| **normal form (NFC)** | Unicode's standard way of writing a character sequence, so the same text is always the same code points. |
| **canonical bytes** | the one exact byte sequence for a record, so that it always hashes the same. |
| **receipt** | a small record of what was read or heard, the verdict on it, and a hash. The only thing Vinti takes from Shruti and aKriti. |
| **verdict path** | any code whose output reaches a hash or an accept/refuse decision. It must be identical on every machine. |
| **margin** | how much better a reading scores than its closest rival. |
| **friend** | one independent measurement or check, named after a mascot. |
| **pack** | the data for one language: letter classes, script rules, number words, checks. |

## 2. Unit suffixes (closed list)

Every number's name ends in its unit. A suffix not in this table may not be used.

| Suffix | Counts | Example |
|---|---|---|
| `_byte`, `_bytes` | bytes of UTF-8 or of a file | `start_byte`, `len_bytes` |
| `_cp` | Unicode code points | `len_cp` |
| `_akshara`, `_aksharas` | aksharas | `count_aksharas` |
| `_idx` | a position counted from 0 | `page_idx` |
| `_no` | a position counted from 1, as people say it | `page_no` |
| `_px` | pixels | `width_px` |
| `_bp` | basis points: hundredths of a percent, 0 to 10000 | `score_bp` |
| `_ms` | milliseconds | `clip_len_ms` |
| `_frames` | audio or image frames | `len_frames` |
| `_hz` | samples per second | `sample_rate_hz` |
| `_max`, `_min` | a limit; follows the unit | `line_len_bytes_max` |

## 3. State prefixes

| Prefix | Means |
|---|---|
| `raw_` | as received; not yet checked or normalised |
| `nfc_` or suffix `_nfc` | known to be in normal form |
| `claimed_` | proposed by an untrusted source; not yet checked |
| `checked_` | has passed the check it names |

## 4. Fixed covenants (Art. 21)

These never change. A different choice is a new format with a new version.

| Thing | Fixed as |
|---|---|
| Hash | SHA-256 |
| Scores | 32-bit signed integers in basis points |
| Audio into a checker | 16 kHz, mono, 16-bit signed |
| Images into a checker | 8-bit grey; resolution to be fixed in stage 7 |
| Text that is hashed | UTF-8, normal form NFC, Unicode version pinned in the crate |
| Integers that are stored | explicit width, little-endian |

## 5. Borrowed on purpose (Art. 20)

Everything shipped is our own code, except:

| Borrowed | Why |
|---|---|
| Published standards (Unicode, RFC 6962, RFC 8785) | so others can check us |
| The Rust and Go compilers; the operating system | unavoidable |
| Unicode's data files | the source of truth for scripts |
| Audited cryptography | a home-made hash or signature is a known way to fail |
| Open model weights, for aKriti's drafter only, declared with licence and lineage | starting material; never used in Shruti or in any checker (ADR-0004) |

## 6. Reference machines (Art. 23)

Not chosen yet: one inexpensive Android phone and one old laptop.
