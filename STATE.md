# State

**Last verified:** 2026-11-11. Keep this file under 60 lines.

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
- Akshara splitting, canonical bytes, hashes, receipts, number checks.
- A remote. CI has never run.
- `cargo-deny` is not installed on the development Mac, so `just audit` has not run.

## Next
Classify Devanagari code points from Unicode's data, then the akshara grammar as a
state machine. The commit list is in the aKriti repository at `docs/build-plan.md`
section 5.

## Open decisions
- Whether this repository is public or private on GitHub (ADR-0001).
- The two reference machines (constitution Art. 23).

## Known wrong or uncertain
- Nothing in this repository has been run on Linux or on x86.
