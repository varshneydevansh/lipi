# 0004: Borrowed model weights are allowed only in aKriti's drafter [SUPERSEDED 2026-11-29]

**Date:** 2026-11-11. **Status:** superseded (2026-11-29) by the Pragmatic Open-Weights Policy below and Constitution Art. 20.

## Context
Art. 20 allowed open model weights as declared starting material for any project.
Devansh has narrowed it: everything is our own implementation, and at most aKriti
may start from open weights.

## Decision
- **Shruti:** no borrowed weights. Its speech models are trained by us from scratch on
  data we are licensed to use. Other models may be run in experiments as baselines.
- **aKriti:** open weights may be used for one part only, the drafter that proposes
  text. The checker that gives the verdict is trained by us from scratch.
- **Vinti:** has no neural model of its own.
- Which open weights aKriti uses is chosen by measurement when aKriti starts, and
  recorded in a decision record with licence, version and hash.

## Amended 2026-11-29 (Superseded by Pragmatic Open-Weights Policy)

- **Both aKriti and Shruti** may bootstrap from permissive open weights (Apache-2.0, MIT, BSD, OpenMDW-1.1) and necessary open tools/teachers, recorded with full licence, version, and hash in the model manifest.
- **Exact open-weight backbones are chosen later by measurement** (e.g., comparing new Gemma VLMs, Qwen-VL, Chandra-style OCR/VLMs for aKriti; and Haru-4B or compact speech backbones for Shruti) behind clean, swappable engine adapters (`aKritiDoc`, `ShrutiTranscript`).
- **Trust and differentiation stay owned by us:** deterministic verification, 7-Friend visual evidence lenses, 3-tier non-destructive restoration/super-resolution, per-word Hinglish script rendering, two-code Hindi number read-back, and Vinti's court-notary ledger.
