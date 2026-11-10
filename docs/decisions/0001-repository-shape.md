# 0001: Four repositories, one shared core

**Date:** 2026-11-11. **Status:** accepted.

## Context
Shruti (speech) and aKriti (documents) share real code: Indian text handling, number
checks, integer maths, hashes and receipts. Neither should depend on the other. Vinti
(court records, Go) shares only file formats. Devansh wants Shruti and aKriti public and
Vinti private while it is built.

## Decision
- `lipi`: the shared core, schemas, test vectors and this constitution.
- `shruti`, `akriti`: each product's engine, service and apps.
- `vinti`: private, Go. It shares schemas, test vectors and one compiled rules file.

While developing, the repositories sit side by side and products point at the local
core with a path override. A tagged version is needed only for a release.

## Visibility of `lipi`
Set when the GitHub repository is created. Recommended: public. A verdict that others
cannot re-run is not checkable, and the public products could not be built by anyone
else without it.

## Consequences
- Four sets of checks to keep green. The same `just` commands exist in each.
- A change that spans the core and a product is two commits in two repositories.

## Revisit when
The core has an outside user, or a second maintainer joins.
