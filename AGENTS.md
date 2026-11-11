# Guide for any agent working in this repository

Read these first, in order: `STATE.md`, `CONSTITUTION.md`, `GLOSSARY.md`.

## What this repository is
The shared core of Shruti (speech), aKriti (documents) and Vinti (court records).
Its output is hashed and compared across machines, so it must be identical everywhere.

## Rules that are easy to break
1. **One concept per commit**, about 150 hand-written lines, using `.gitmessage`.
2. **No decimals, clocks, randomness or map iteration order** on any path to a hash.
3. **No new dependency** without its own commit and a written reason.
4. **Every number's name ends in a unit** from `GLOSSARY.md` section 2.
5. **Never write cryptography.** Hashes and signatures come from audited code.
6. **Nothing merges to `main`** until Devansh has explained it back and worked one
   input through by hand. Mark your commits `Assisted-by:`.
7. **A panic is a bug.** Library code returns errors and never prints or logs.

## Commands
| Do | Run |
|---|---|
| once after cloning | `just setup` |
| before every commit | `just check` |
| read the history as a course | `just course` |
| check dependencies | `just audit` |

## Skills in this repository
| Skill | Use |
|---|---|
| `explain-back` | the check every commit must pass before it merges; results go in `docs/course/progress.md` |
| `socratic-tutor` | teaching a whole topic by questions (Jane Street, MIT, unchanged) |

## Where things are
| Path | Holds |
|---|---|
| `crates/lipi-core/` | text, numbers, canonical form, hashes, receipts |
| `docs/decisions/` | decisions, numbered, never deleted |
| `CHANGELOG.md` | what a user of this code would notice |

## Where the plans are
In the aKriti repository under `docs/`: `START-HERE.md`, `build-plan.md`,
`learning-ladder.md`, `master-spec-2026-11.md`.

## Do not touch without asking
`CONSTITUTION.md`, `LICENSE`, `rust-toolchain.toml`, anything under `docs/decisions/`.
