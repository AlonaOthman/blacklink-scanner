# ADR-0002: Finding-Centric Domain Model

- Status: Accepted (planned)
- Date: 2026-07-11

## Context

Current primary result concept is `suspicious_domains`, which is too narrow for IP/CIDR/URL/heuristic/enrichment workflows and analyst triage.

## Decision

Promote `Finding` as the core result entity with fingerprint, severity, confidence, evidence, enrichment, and triage status. Keep compatibility shims for older report consumers where needed.

## Consequences

- Report schema evolution required
- Baseline/diff becomes more accurate
- GUI can implement real triage queues
