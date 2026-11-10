# State

**Last verified:** 2026-11-11. Keep this file under 60 lines.

## Where we are
Stage 0 (workshop) is complete on branch `stage-0-workshop`, waiting for Devansh's
explain-back before it merges to `main`.

## What works
- `just check`: formatting, lints, one test, and a WebAssembly build of the empty core.
- The commit hook rejects messages that do not follow the template.

## What does not exist yet
- Any feature. `lipi-core` is an empty crate with a header.
- A remote. CI has never run.
- `cargo-deny` is not installed on the development Mac, so `just audit` has not run.

## Next
Stage 1, the shared core, starting with commit 1.1: check and convert text to its
normal form. The commit list is in the aKriti repository at `docs/build-plan.md`
section 5.

## Open decisions
- Whether this repository is public or private on GitHub (ADR-0001).
- The two reference machines (constitution Art. 23).

## Known wrong or uncertain
- Nothing in this repository has been run on Linux or on x86.
