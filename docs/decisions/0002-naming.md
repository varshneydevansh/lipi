# 0002: Names carry kind and unit

**Date:** 2026-11-11. **Status:** accepted.

## Context
Devansh comes from LibreOffice, where prefixes such as `r`, `p`, `x` and `n` tell the
reader what a C++ name refers to. Rust and Go show that in the type, and the Rust
compiler warns on `nCount`. What no language shows is the unit of a number or the
state of a piece of text. Mixing those up is the bug that breaks a hash.

## Decision
A name has the shape `[state_]noun[_unit][_qualifier]`.

| Instead of | Write |
|---|---|
| `start` | `start_byte` |
| `page` | `page_idx` (from 0) or `page_no` (from 1) |
| `text` | `text_nfc` or `raw_text` |
| `score` | `score_bp` (basis points) |

Booleans start with `is_`, `has_`, `can_` or `should_`. The allowed unit suffixes are
listed in `GLOSSARY.md`; a new one is added there in the commit that first uses it.

C++ and UNO code written for LibreOffice keeps LibreOffice style unchanged.

## Consequences
Names are longer. Reviews check the suffix against the glossary.
