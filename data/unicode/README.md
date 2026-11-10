# Unicode data files

Unicode's own data, pinned to one version and kept in the repository so that builds
need no network and every table can be traced to its source. These files are borrowed
on purpose (constitution Art. 20) and are never edited by hand.

**Version:** 18.0.0. Source: `https://www.unicode.org/Public/18.0.0/ucd/`.
**Licence:** Unicode License v3 (`18.0.0/LICENSE-UNICODE.txt`).

| File | Used for | SHA-256 |
|---|---|---|
| `UnicodeData.txt` | combining classes and decompositions | `0736451de439ae7baf1425136617da495e09ee5afbe6e394374db7009ea08950` |
| `CompositionExclusions.txt` | characters that must not be recomposed | `c759b100e9ae8960ae6b50fc5765950a7581fd9f30d4ef95f68f25a6d97e818e` |
| `NormalizationTest.txt` | Unicode's official conformance tests | `25a50d816764b04abfb4a646d3eb2b2a803284c3873d9a06757b94fe4513dde3` |

Moving to a newer Unicode version is a decision record plus a re-run of every test,
because it can change hashes.
