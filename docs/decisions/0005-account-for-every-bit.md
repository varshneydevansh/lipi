# 0005: Account for every bit; accuracy before size

**Date:** 2026-11-17. **Status:** accepted. Decided by Devansh on 2026-11-16. Adds a motto and Articles 27 to 29.

## Context
Devansh set one motto for Shruti, aKriti and Vinti: account for every bit. Every
binary, every byte and every detail must have a reason we can state.

He also set a priority. A published voice model of 4.5 million parameters showed
that a model can be made very small, but it misheard some words. He ruled that
accuracy comes before memory or size, most of all where Vinti depends on Shruti
and aKriti. Smaller, less accurate models are acceptable for light uses such as
LibreOffice, Collabora Office and FilterTube.

The two can look opposed. They are not: counting every bit tells us where a bit
buys accuracy and where it is wasted.

## Decision
- **Motto:** account for every bit. It is written at the top of the constitution.
- **Art. 27, accuracy before size.** A model is first made accurate enough for a
  court, and only then made small. Each model ships in two tiers from one runtime.
- **Art. 28, bits go where measurement says.** Model size and the precision of each
  layer come from a measured curve of accuracy against size.
- **Art. 29, every shipped file is in the ledger.** One file lists each shipped
  binary and model file with its size, peak memory, speed and reason. A check
  fails if a file is missing or over its budget.

The two tiers and the ledger are Claude's proposals for carrying out the ruling.
Devansh approved writing them in on 2026-11-17.

## Consequences
- Each model is trained and measured twice, once per tier. That is more work.
- The accurate tier may not fit the cheap phone of Art. 23. It needs its own named
  reference machine, which is still to be chosen.
- No model size may be promised before its curve is measured.
- The ledger and its check do not exist yet. They are added in their own commit
  before the first release. Until then Art. 29 is checked by review.
- Every new shipped file now costs one ledger line and one stated reason.
