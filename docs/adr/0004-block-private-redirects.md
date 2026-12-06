# ADR-0004: Default block private redirect follow during external verification

## Status
Accepted (2026-07-12)

## Context
External redirect verification actively follows `Location` chains. Following into
link-local / private / loopback addresses risks SSRF-style probes against internal
infrastructure during IR scans of public sites.

## Decision
- Add `DetectConfig.block_private_redirects` default **true**.
- When enabled, stop following a redirect hop whose next URL host resolves to a
  non-public address (literal IP or documented non-public classification).
- Enterprise/lab can opt out with CLI `--allow-private-redirects` or GUI toggle.
- Effective value is recorded in `policy_audit.block_private_redirects`.

## Consequences
+ Safer default for production IR
+ Auditable policy flag
- May truncate redirect chains that intentionally land on internal hosts (opt-out available)
