# 0003: Apache-2.0 for the core (supersedes MPL-2.0 draft)

**Date:** 2026-11-11 (updated 2026-12-07). **Status:** accepted for `lipi`, `aKriti`, and `Shruti`.

## Context
The goals pull in different directions: wide use and learning, a company later, use
inside LibreOffice, and private downstream products (`DOKEY`, `Vinti`) that embed `lipi`
without file-level copyleft friction.

| Licence | Others may use it in closed products | File-level copyleft on edits | Fits LibreOffice | Explicit patent grant |
|---|---|---|---|---|
| Apache-2.0 | yes | no | yes | yes |
| MPL-2.0 | yes | yes (modified MPL files must be disclosed) | yes | yes |
| AGPL-3.0 | only by buying a licence | yes | extension only | yes |
| Source-available | limited | n/a | no | varies; not open source |

## Decision
**Apache-2.0** for code in `lipi`, `aKriti`, and `Shruti` (superseding the initial
2026-11-11 MPL-2.0 draft). It aligns all three open-source repositories on one permissive
licence with an explicit patent grant, keeps `lipi` open to audit and LibreOffice
integration, and lets private products (`DOKEY`, `Vinti`) embed and extend it cleanly.

Not covered by this licence, and decided elsewhere:
- **Model weights:** each records separate `weights_licence` and `data_licence` fields in its manifest (Art. 20).
- **Names, logos and character artwork:** all rights reserved.
- **DOKEY and Vinti:** private / proprietary.

Contributions are accepted under Apache-2.0 with a sign-off line.

## Revisit when
A company is formed. Get a lawyer's review then. This record is engineering judgement,
not legal advice.
