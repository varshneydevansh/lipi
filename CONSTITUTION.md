# Constitution of the lipi family (lipi, DOKEY, Shruti, aKriti, Vinti)

**Version 0.6, 2026-12-04.** The canonical copy lives in the `lipi` repository. Shruti, aKriti, DOKEY, and Vinti follow this version.

> **Motto: account for every bit.** Every binary, every byte and every detail has a reason we can state.

It changes only by a decision record in `docs/decisions/` and a commit that touches nothing else (Art. 1).

Each article has a rule and a reason.

---

## 1. Articles

**Art. 1. Precedence.** This file outranks `AGENTS.md`, decision records and every other document. Code and tests outrank prose. It changes only by a decision record and a commit that touches nothing else.
*Reason: one short, stable set of rules is the only kind that gets followed.*

**Art. 2. One concept per commit.** Each commit teaches one idea, stays near 150 hand-written lines, builds, passes `just check`, and uses the commit template. History on `main` is linear and never rewritten after pushing.
*Reason: the history is the course. A step that does not build cannot be learned from.*

**Art. 3. Explain before commit.** Nothing is committed that the owner cannot explain line by line. See §4 for the three zones.
*Reason: the purpose is understanding. Code nobody understands is debt on day one.*

**Art. 4. Names carry kind and unit.** A name has the shape `[state_]noun[_unit][_qualifier]`, with units from the glossary. Booleans start with `is`, `has`, `can` or `should`. A kind that crosses a public boundary is its own type.
*Reason: the compiler sees `u32`. Only the name or the type can say bytes, aksharas or page number.*

**Art. 5. Native style in every language.** Rust follows rustfmt, clippy and the API Guidelines. Python (training/evals) follows ruff and PEP 8. C++ inside or beside LibreOffice follows LibreOffice style, prefixes included. Kotlin/Swift (thin mobile UI) follow their platform linters.
*Reason: fighting a community's tools costs more than a house preference returns.*

**Art. 6. Machines enforce what machines can.** Formatting, lints, tests, licences and message format are checked by `just check` and CI, with zero warnings.
*Reason: attention is scarce. Spend it on names and design.*

**Art. 7. Predictable shape.** Flat `crates/`, one concept per file, no `util`, a six-line header on every file, method names from the verb table.
*Reason: a reader or an agent should find things by guessing the name.*

**Art. 8. A bug is fixed when its test exists.** Tests ship in the same commit as the code. In the core, the known-answer vector is written first.
*Reason: untested fixes return.*

**Art. 9. Two-Zone Determinism Boundary.** Updated 2026-12-01.
- **Zone 1 (Deterministic Ledger & Verification Core):** Code whose output is hashed (`lipi-core`, canonical serialization, SHA-256/Ed25519 receipts, integer calendar/scoring, court verifier kernels) uses integers only, explicit widths, ordered iteration, pinned dependencies, and no ambient state. It passes identical golden vectors on three platforms.
- **Zone 2 (Probabilistic ML Proposals):** Neural models (aKriti VLMs, Shruti speech/duplex models, Sinkhorn/ranking heuristics) may run in floating-point on GPU/NPU/CPU. Their outputs cross into Zone 1 only after canonical quantization/normalization, carrying `model_id`, `adapter_hash`, `input_hash`, and `output_hash` inside the signed receipt.
*Reason: "same bytes on every machine" governs verification and receipts without crippling modern neural inference.*

**Art. 10. Limits and assertions.** Every loop, buffer and input has a named maximum with a unit. Functions assert their invariants.
*Reason: unbounded input is a failure mode in a court system.*

**Art. 11. Errors are values; panics are bugs.** Libraries return typed errors and never panic on input, print or log. Logs never contain document content, transcripts or party names.
*Reason: callers must be able to handle failure, and court material must not leak.*

**Art. 12. Unsafe is quarantined.** `unsafe` is forbidden except in the named FFI crate, where each block has a `SAFETY` comment, a safe twin and a Miri run.
*Reason: memory safety is why we chose Rust.*

**Art. 13. Dependencies are liabilities.** Each is added in its own commit with a written reason, and passes the licence and advisory check.
*Reason: every dependency is code that must be trusted, updated and explained.*

**Art. 14. Measure, budget, record.** No optimisation without a benchmark. No hot function without a budget on the reference machine. No allocation in hot loops. Binary size is tracked.
*Reason: efficiency is a measured property, not an intention.*

**Art. 15. Write once.** A concept has one implementation, in the lowest crate its users share. Agreement across languages is proven by shared test vectors.
*Reason: duplicated logic diverges, and here divergence changes hashes.*

**Art. 16. One home per fact.** See §5.
*Reason: records kept elsewhere or later are records not kept.*

**Art. 17. Documents have a kind and a status.** Every document says what it is (tutorial, how-to, reference, explanation, decision, research, archive) and whether it is active. Superseded documents are moved and marked the same day. At most about 15 documents are active.
*Reason: stale plans mislead people and agents equally.*

**Art. 18. Reproducible by default.** Toolchains pinned, lockfiles committed, and every experiment records commit, config, data hash, seed and hardware.
*Reason: a result that cannot be rebuilt cannot be trusted or taught.*

### Articles 19–26: the engineering philosophy

Added 2026-11-10 and 2026-11-11 at Devansh's request. The models are George Hotz (comma.ai, tinygrad), Terry A. Davis (TempleOS), Leslie Lamport and Elon Musk. Together: one person can understand the whole system, constraints are chosen on purpose, the design is written down and checked before the code, and nothing is optimised that should not exist.

**Art. 19. A line budget.** Each core crate has a maximum line count, written in its header and checked by CI. Raising it needs a decision record. Starting budgets: `lipi-core` 2,000 lines, the integer verifier kernel 1,000.
*Reason: tinygrad keeps a hard line limit on its core. A limit forces the simple design and keeps the code readable in one sitting.*

**Art. 20. Our own core implementation, pragmatic boundaries.** Updated 2026-12-06.
- **What we own and understand line by line:** our domain engines, canonical formats (`lipi-core`, `aKritiDoc`, `ShrutiTranscript`), verification/notary logic, adaptive routing, evaluation harnesses, and product UX.
- **Permitted building blocks (minimal dependencies, declared in manifests/lockfiles):** audited cryptography; mature standard libraries/crates for commodity plumbing (HTTP/TLS, compression, Postgres drivers, UniFFI); published standards and Unicode data; Python/PyTorch training tooling; LibreOffice bindings; and **permissive open model weights only** (Apache-2.0, MIT, OpenMDW-1.1) where strictly needed for **aKriti and Shruti**—never pulling unnecessary external AI projects as runtime dependencies.
- **Manifest & Licence Hygiene:** Every `ModelManifest` records separate `weights_licence` and `data_licence` fields plus SHA-256 hashes. Shipped `weights_licence` is strictly permissive (`Apache-2.0`, `MIT`, `OpenMDW-1.1` only; `CC-BY-4.0` is allowed for training/eval `data_licence` only, never for shipped weights). **No GPL runtime dependencies** (e.g., eSpeak) are permitted inside shipped binaries.
- **Goal:** account for every bit where it buys product accuracy, speed, or auditability—never reinvent commodity plumbing at the expense of shipping real models.

**Art. 21. Scoped format covenants.** Updated 2026-12-06. Fixed covenants apply strictly to their exact domain so they never cripple model quality:
- **Deterministic hashes & scores:** SHA-256 over canonical little-endian bytes; scores in `BasisPoints(i32)`; dates as integer calendar arithmetic.
- **Audio (48 kHz master clock):** Canonical `SampleIdx` runs on a **48 kHz master clock** so every downstream rate is an exact integer ratio (`24 kHz` bus = `÷2`, `16 kHz` ASR/Kuroko = `×2/3`, `7.5 Hz` duplex = `6,400` samples, `25 Hz` turn-taking = `1,920` samples, realigning every 800 ms).
- **Images:** Full-color, dynamic multi-resolution input for aKriti VLM, stamp isolation, and 2-tier non-destructive restoration (generative/diffusion SR excluded from evidence); 8-bit greyscale applies only to lightweight pixel-syndrome hashes and Zone 1 checker inputs.

**Art. 22. Replay is the regression test.** Updated 2026-12-01. Every release replays recorded Zone 1 inputs and logged Zone 2 ML proposals through the verification and ledger pipeline and must reproduce all Zone 1 outputs and receipts byte for byte. Zone 2 neural models are regression-tested against pinned benchmark scorecards and kill thresholds.
*Reason: verification must be byte-exact across platforms without falsely demanding bit-identical GPU matmuls across hardware.*

**Art. 23. The reference machine is a cheap one.** Budgets are set on an inexpensive Android phone and an old court laptop, named in the glossary. The developer's Mac is not the target.
*Reason: compute is scarce where this will run. If it is fast there, it is fast everywhere.*

**Art. 24. Say what was used.** The project states openly that AI tools (Codex, ChatGPT, Claude) helped with research and code, and each such commit carries an `Assisted-by:` line.
*Reason: honesty about method is part of work that others can learn from.*

**Art. 25. Specify before you code.** Anything that is distributed, concurrent or hashed gets a short written specification first: what it does, and the properties that must always hold. Where it can be executed as a model, it is.
*Reason: Lamport's rule that writing is how you find out you have not thought it through. Our own Vinti model found 17 flaws that prose had hidden.*

**Art. 26. Question, delete, simplify, speed up, automate, in that order.** First ask whether the requirement is right. Then remove the part or step. Only then simplify, then make it fast, then automate it.
*Reason: Musk's five steps. The commonest waste is optimising something that should not exist. Our rule "remove a friend before optimising it" is this article applied.*

### Articles 27–29: account for every bit

Added 2026-11-17 by ADR-0005, from Devansh's rulings of 2026-11-16.

**Art. 27. Accuracy before size, three compute tiers.** Updated 2026-12-01. A model is first made accurate enough for its target domain; only then is it compressed. Every model family standardizes on **three compute tiers** behind one canonical contract: **Edge / Small** (phones, LibreOffice, old laptops), **Balanced / Desktop** (local Mac/workstation, DOKEY), and **Accurate / Server** (court nodes, multi-page dossiers, heavy reasoning).
*Reason: a wrong word in a court order costs more than memory does, and three explicit tiers eliminate ambiguity between edge, desktop, and server hardware.*

**Art. 28. Bits go where measurement says.** The size of each model, and the precision of each layer in it, are chosen from a measured curve of accuracy against size. The curve is recorded with its experiment (Art. 18).
*Reason: Art. 14 applied to models. A size set by taste wastes bits in one layer and starves another.*

**Art. 29. Every shipped file is in the ledger.** One file lists each binary and each model file we ship, with its size, its peak memory, its speed on the reference machine and the reason it exists. The check fails if a shipped file is missing from the ledger or has grown past its budget.
*Reason: the motto, made checkable by a machine (Art. 6).*

### Article 30: cross-project craft, stacked commits & the 12 invariants

Added 2026-12-03 at Devansh's request. Applies across all five repositories (`lipi`, `aKriti`, `Shruti`, `DOKEY`, `Vinti`).

**Art. 30. Stacked commits, extreme simplicity, Socratic mastery, and the 12 engineering invariants.**
- **Stacked-commit discipline (`pstack` habit):** Break multi-step features into small, stacked, single-concept commits/PRs (each compiling and passing tests on its own, matching Art. 2) rather than monolithic diffs.
- **Extreme simplicity, discriminated unions & AI linting (applies across all repos; reinforces `pstack` & Art. 19/26):** Question every big-picture abstraction and ruthlessly cut branches and LOC by 2–4×. Write strictly typed code using exhaustive discriminated unions (Rust `enum`s such as `Verdict::Accepted | Ask | Unread` and `Tier::Edge | Balanced | Accurate`) so illegal states cannot compile, and enforce machine-checked AI linting rules (`clippy::pedantic`, `deslop-please`, `ruff`, and `xtask` LOC/architecture gates) so neither humans nor agents introduce bloat.
- **Executable code over unstructured agent prose (`@poteto` / Lauren ablation rule):** Treat unstructured agent-facing text (`AGENTS.md`, skills, rules, long spec prose) as a liability unless it earns its context window. Classify prose into (a) restates code/types → delete, (b) mechanically enforceable → convert into types, lints, compiler checks, or tests, then delete the prose, and (c) irreducible judgment call → keep only if concise and proven via a blinded 3-replicate ablation eval (full vs. domain-only vs. minimal root instructions, pre-registered prune rule, transcript leak audit, blinded diff grading). Turn recurring agent failure modes into tests or lints, never more prose.
- **Type-along & Socratic mastery (extends Art. 3 & §4):** Core logic and math blocks are typed by Devansh in the IDE with line-by-line mathematical explanations and verified via a Socratic explain-back check (`socratic-tutor`) before committing.
- **8 Interaction & Perceived-Speed Invariants (all user-facing UIs, voice, and editors):**
  1. **Coyote time:** Brief grace window after a user releases a press/drag/utterance so late micro-corrections still land cleanly.
  2. **Hitstop:** Intentional micro-pause (30–60 ms) on high-stakes confirmations (seal lock, verified citation snap, irreversible commit) so state change registers unmistakably.
  3. **Impact frame:** Crisp single-frame visual highlight on newly grounded pixels, masks, or verified spans.
  4. **Perceived latency:** Stream first visual/text tokens and coarse results immediately rather than blocking on full-pipeline completion.
  5. **Optimistic UI:** Reflect local selection, uploads, and safe edits immediately, reconciling cleanly if verification rejects or flags them.
  6. **Graceful degradation:** When heavy GPU/VLM or network tiers fail or time out, fall back cleanly to fast local CPU/edge tiers with an explicit status badge rather than crashing or hanging.
  7. **Progressive disclosure:** Show the verified answer and highlighted source first; expand masks, raw JSON receipts, math traces, and `<think>` steps on demand.
  8. **Information scent:** Every badge, mask, region ID, and error clearly signals what clicking it will reveal.
- **4 Formal Systems & Verification Invariants (all protocols, verifiers, and pipelines):**
  9. **Liveness:** Every request, escalation, or notary step must eventually terminate with a verified output, a structured abstention, or a typed error—never hang indefinitely.
  10. **Deadlock freedom:** No circular lock or wait dependencies between UI workers, inference queues, escalation routers, or `bahi`/notary peers.
  11. **Linearizability:** State mutations in `bahi`, document revision logs, and receipt chains appear atomic and strictly ordered.
  12. **No vacuously true checks:** Zero-item, empty-crop, empty-span, or skipped-assertion paths MUST NOT silently return `true`/`pass`. Every check asserts non-empty witness evidence or returns an explicit `abstain`/`fail` state.
- **10 Core Systems Architecture Practices (applied across all five repos):**
  1. **Explicit state machine:** Model bounded pipelines, escalation gates, and session flows as explicit finite state machines rather than ad-hoc booleans.
  2. **Local-first:** Core engines, restoration, and verification run offline on local hardware with zero required cloud dependency.
  3. **PII/secret redaction:** Never log party names, document text, transcripts, or signing keys (reinforcing Art. 11).
  4. **Audit log** & 5. **Event-sourced:** Record append-only `bahi` ledger events and signed receipts so every Zone 1 output replays byte-for-byte (Art. 22).
  6. **Versioning schemas:** Tag every canonical record and receipt with an explicit `schema_version` (and crypto `alg`/`hash` tag for post-quantum agility) so historical court records verify forever.
  7. **Composable primitives:** Build small, pure modules (`Beer-Lambert`, `Radon`, `Akshara`, `RegionID`) that compose cleanly over typed boundaries.
  8. **I/O bound vs compute bound:** Separate async/parallel I/O (PDF unpack, image decode, storage reads) from batched GPU/CPU compute.
  9. **Control plane vs data plane:** Keep thin deterministic Rust orchestration, routing, and verification separate from heavy GPU/NPU model workers.
  10. **Preemptive pluralization:** Design schemas and APIs for cardinality `N` (`pages`, `stamps`, `adapters`, `tenants`) upfront wherever refactoring `1 -> 2` later would break wire formats.
*Reason: fast-feeling products and court-grade verifiers share one root—explicit guarantees on every millisecond and every edge case.*

---

## 2. Naming

### 2.1 Why not literal LibreOffice prefixes in Rust
- LibreOffice's required prefixes (`r`, `p`, `x`, `a`) carry what C++ cannot show at the point of use: reference, pointer, UNO reference, value.
- Rust's types already show that, and the Rust compiler warns on `nCount`, `rDoc` and `bDone`.
- What no language shows is the **unit** and the **state** of a value. Those mistakes break hashes and misplace boxes.

So the rule keeps the purpose of the LibreOffice convention: the name tells you what you are holding.

| Instead of | Write | Because |
|---|---|---|
| `start` | `start_byte` | a byte offset is not a character position |
| `count` | `akshara_count` | says what is counted |
| `page` | `page_idx` (from 0) or `page_no` (from 1) | off-by-one errors live here |
| `text` | `text_nfc` or `raw_text` | only normalised text may be hashed |
| `width` | `width_px` | LibreOffice's own unit names: `px`, `pt`, `twip`, `mm100` |
| `score` | `score_bp` | basis points; integers, not fractions |
| `len` | `len_frames`, `len_ms` | audio lengths differ by 100× between units |

### 2.2 Rust

| Item | Convention | Example |
|---|---|---|
| Crate | `product-role` | `lipi-core`, `shruti-render` |
| Module, file | `snake_case` noun; no `mod.rs`, no `util` | `akshara.rs` |
| Type | `UpperCamelCase`, no product prefix | `Akshara`, `CanonError` |
| Unit type | `<Noun><Unit>` over a fixed-width integer | `PageIdx(u32)`, `ByteOffset(u32)`, `BasisPoints(u16)` |
| Function | `snake_case`, verb first | `segment_aksharas` |
| Number | `noun_unit[_qualifier]` | `line_len_bytes_max` |
| Boolean | `is_`, `has_`, `can_`, `should_` | `is_orphan` |
| Constant | `SCREAMING_SNAKE` with unit | `PAGE_COUNT_MAX` |
| Error | `<Module>Error` enum | `CanonError::FloatNotAllowed` |
| Test | `<subject>_<situation>_<expectation>` | `segment_leading_matra_is_orphan` |

### 2.3 Method verbs (closed list; a new verb needs a glossary entry)

| Template | Meaning |
|---|---|
| `new`, `with_<x>`, `from_<x>`, `try_from_<x>` | construct; `try_` can fail |
| `as_<x>` / `to_<x>` / `into_<x>` | free view / costly conversion / consuming conversion |
| `is_<x>`, `has_<x>`, `can_<x>` | question; returns `bool`; no side effects |
| the noun, with no `get_` | getter |
| `len_<unit>()`, `count_<things>()` | extent, always with a unit |
| `parse_<x>` | text to value; can fail |
| `encode_<x>` / `decode_<x>` | value to bytes and back |
| `read_<x>` / `write_<x>` | to or from an I/O handle |
| `load_<x>` / `save_<x>` | to or from a path |
| `check_<x>` | validate; no mutation |
| `verify_<x>` | check a proof or signature |
| `<x>_into(&mut out)` | fill a caller's buffer; does not allocate |

### 2.4 Python (training and evals only)
- `snake_case`, the same unit suffixes as Rust: `clip_len_ms`, `page_idx`.
- Tensors carry a shape suffix defined in the module header: `logits_btv`, `mask_bt`.
- Constants with units: `SAMPLE_RATE_HZ`.
- Type hints on every public function.

### 2.5 C++ and UNO code for LibreOffice
LibreOffice style, unchanged: `x` UNO reference, `p` pointer, `r` reference, `n` integer, `b` boolean, `s` string, `a` value object, `m_` members, `lcl_` file-local. Match the file being edited.

The automated fetch of the LibreOffice wiki was blocked, so compare this list with the wiki's `Development/LO_Code_Style` page before treating it as exact.

---

## 3. Commits

### 3.1 Template (`.gitmessage`, checked by a hook)

```text
<type>(<scope>): <imperative summary, at most 72 characters>

Why:       The problem or question this step answers.
What:      What changed, in plain words. Name the one new concept.
Builds on: <short sha or chapter tag> and what that step left open.
Verify:    The exact command, and what you should see.
Read:      Where to start reading; spec section; further reading.

Lesson: <one sentence worth remembering>
Changelog: added | changed | fixed | removed | security | skip
Bench: <benchmark> <before> -> <after> <unit> @ <machine id>
Refs: ADR-0007, EXP-0012
Assisted-by: <tool and model>; explain-back done
```

- `type`: `feat`, `fix`, `test`, `refactor`, `perf`, `docs`, `build`, `ci`, `exp`, `data`, `chore`.
- Always required: subject, `Why`, `What`, `Verify`, `Lesson`, `Changelog`.

### 3.2 Rules
1. If the subject needs "and", split the commit.
2. About 150 changed hand-written lines. Above 400 needs a sentence of justification.
3. A dependency, a rename, and a formatting change are each their own commit.
4. Every commit passes `just check`.
5. Chapters are tags (`ch01-normalize`, `ch02-akshara`). Checking out a tag gives a working system that does one more thing.
6. `just course` builds the course index from the `Lesson:` lines.
7. After pushing, mistakes are corrected by a new commit with `Corrects: <sha>`. The correction is itself a lesson.

---

## 4. Who writes what

| Zone | What | Rule |
|---|---|---|
| **A. Core** | `lipi-*`, integer decoders, hashing, canonical forms, the allocation rules | An agent drafts it in teaching-size commits. It merges only after Devansh passes the explain-back checklist **and** works one input through by hand. *(Decided 2026-11-11.)* |
| **B. Glue** | CLIs, training scripts, CI, build files, workbench UI | An agent may draft. Commit after the checklist, with `Assisted-by:`. |
| **C. Generated** | lockfiles, bindings, snapshots | Regenerated by a `just` recipe. Never hand-edited. |

**Explain-back checklist:**
1. I can say in one sentence what this commit does and why, without looking.
2. I traced one concrete input through every new line by hand.
3. For each new dependency, allocation or `unwrap`, I know why it is there and what the alternative was.
4. I can name an input that would break it, and the test that covers it.
5. I predicted the test result before running it.
6. I could rewrite this from a blank file tomorrow.
7. The diff contains nothing I did not ask for.

If any answer is no, the commit shrinks until it is yes.

---

## 5. One home per fact

| Record | Holds | Written |
|---|---|---|
| Commit message | the why and how of one step; the lesson | every commit |
| `CHANGELOG.md` | what a user would notice | same commit as the change |
| `docs/decisions/NNNN-*.md` | a decision costly to reverse | before the code |
| `experiments/EXP-NNNN/card.md` | hypothesis, metric, **kill threshold**, budget; later the result | card committed **before** the run |
| `GLOSSARY.md` | terms and the unit registry | the commit that first uses a term |
| `STATE.md` | where the project is now; 60 lines at most | any commit that changes the answer |

A 15-minute weekly close checks for stale experiments, stale drafts and an old `STATE.md`.

**File header, every source file:**

```rust
// SPDX-License-Identifier: Apache-2.0
//! <One sentence: what this module is for.>
//!
//! Why it exists: <what would be wrong or missing without it>.
//! Invariants:    <what is always true of the values here>.
//! Units:         <which suffixes appear, e.g. offsets in _bytes>.
//! Determinism:   <integer-only, hashed | float allowed, not hashed>.
//! Limits:        <maximum input size, depth, count>.
//! Spec:          <standard section, decision record, glossary entries>.
```

---

## 6. Decisions on record

| # | Decision | Record |
|---|---|---|
| 1 | Separate repositories: `lipi`, `aKriti`, `Shruti` (Open Source, Apache-2.0); `dokey`, `vinti` (Private / Proprietary). Rust everywhere for core and services. | `docs/decisions/0001-repository-shape.md` (updated 2026-12-01) |
| 2 | Names carry kind and unit; LibreOffice C++ keeps LibreOffice prefixes | `docs/decisions/0002-naming.md` |
| 3 | Apache-2.0 for open-source repositories (`lipi`, `aKriti`, `Shruti`), superseding earlier MPL-2.0 draft; proprietary for `dokey` and `vinti` | `docs/decisions/0003-licence.md` (updated 2026-12-01) |
| 4 | An agent writes the code; Devansh explains it back and works one input by hand before it merges | §4 |
| 5 | Commit size: about 150 hand-written lines; above 400 needs a sentence of reason | §3.2 |
| 6 | Permissive open weights (Apache-2.0, MIT, OpenMDW-1.1) permitted for both aKriti and Shruti behind canonical contracts (supersedes ADR-0004) | Art. 20 (updated 2026-11-29); `0004` marked superseded |
| 7 | Motto: account for every bit. Accuracy before size; three compute tiers (`Edge / Small`, `Balanced / Desktop`, `Accurate / Server`); a ledger of shipped files | Art. 27–29 (`0005-account-for-every-bit.md`, updated 2026-12-01) |
| 8 | Cross-project `pstack` stacked-commit habit, type-along + Socratic mastery workflow, 12 UX & formal invariants, and 10 core systems architecture practices | Art. 30 (updated 2026-12-04) |

Still open: the two reference machines of Art. 23 (which cheap phone, which old laptop), and the reference machine for the accurate tier of Art. 27.
