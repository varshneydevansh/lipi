# State

**Last verified:** 2026-12-02. Keep this file under 60 lines.

## Where we are
- Stage 0 (workshop) is complete on branch `stage-0-workshop`.
- Stage 1 (shared core) is under way on branch `stage-1-core`, stacked on it.
- Both wait for Devansh's explain-back before they merge to `main`. Rows are tracked in
  `docs/course/progress.md`; none has passed yet.

## What works
- `just check`: formatting, generated-table freshness, lints, tests, WebAssembly build.
- `normalize::to_nfd`, `to_nfc`, `is_nfc`: our own code, generated from Unicode 18.0
  data, passing every line of Unicode's official conformance file.
- The commit hook rejects messages that do not follow the template.

## What does not exist yet
- Akshara splitting (22-script Unicode `Indic_Syllabic_Category` + UAX #29), canonical
  bytes, hashes, receipts, number checks.
- A remote. CI has never run.
- `cargo-deny` is not installed on the development Mac, so `just audit` has not run.

## Next
Classify Indian script code points from Unicode data, then implement the akshara
state machine. See `aKriti/docs/START-HERE.md` and `aKriti/docs/master-spec-2026-11.md`.

## Decisions resolved (2026-12-01)
- Repo visibility (ADR-0001): `lipi`, `aKriti`, and `Shruti` are public open-source
  (Apache-2.0); `dokey` and `Vinti` are private/proprietary.
- Constitution reconciled to v0.4 (Two-Zone Determinism Art. 9 & 22, 3 compute tiers
  Art. 27, open-weights Art. 20).

## Open decisions
- The two reference machines (constitution Art. 23).

## Known wrong or uncertain
- Nothing in this repository has been run on Linux or on x86.
