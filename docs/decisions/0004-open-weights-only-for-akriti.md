# 0004: Borrowed model weights are allowed only in aKriti's drafter

**Date:** 2026-11-11. **Status:** accepted. Decided by Devansh. Narrows Art. 20.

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

## Consequences
- Shruti's first releasable app comes after our own model exists, not before.
- Shruti's runtime only has to run our own architecture, which makes it smaller.
- Shruti will hear less accurately than large models at first. Its value has to come
  from what happens after hearing.
- aKriti's trust never rests on borrowed weights, because the checker is ours.
