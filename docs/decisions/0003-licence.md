# 0003: Mozilla Public License 2.0 for the core

**Date:** 2026-11-11. **Status:** accepted for `lipi`. Shruti and aKriti stay
Apache-2.0 until Devansh changes them.

## Context
The goals pull in different directions: wide use and learning, a company later, use
inside LibreOffice, and courts that must be able to audit the checker.

| Licence | Others may use it in closed products | Changes to our files come back | Fits LibreOffice | Banks and courts accept it |
|---|---|---|---|---|
| Apache-2.0 | yes | no | yes | yes |
| MPL-2.0 | yes | yes | yes (LibreOffice's own licence) | yes |
| AGPL-3.0 | only by buying a licence | yes | extension only | often banned |
| Source-available | limited | n/a | no | varies; not open source |

## Decision
MPL-2.0 for code in this repository. It keeps the core open to audit and reuse, and
anyone who improves these files must publish the improvement.

Not covered by this licence, and decided elsewhere:
- **Model weights:** each has its own licence in its manifest.
- **Names, logos and character artwork:** all rights reserved.
- **Vinti:** private.

Contributions are accepted under the same licence with a sign-off line, as LibreOffice
does.

## Revisit when
A company is formed. Get a lawyer's review then. This record is engineering judgement,
not legal advice.
