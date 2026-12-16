# ADR-008 — Transactions and history

Status: Proposed | Recorded: 2026-12-16 | Specific approval: pending

## Context and problem statement
Material updates and submitted CV history must remain consistent.

## Decision drivers
Approved requirements, architecture boundaries, verifiability and technical risk.

## Considered options
- Atomic state/audit changes and immutable submitted snapshots.
- Untracked overwrites.

## Proposed decision outcome
Atomic state/audit changes and immutable submitted snapshots.

## Consequences
Supports history integrity; deletion and retention policy remains open.

## Confirmation
Inject rollback failures and verify history and references.

## References
SAD-003; [SAD register](../02-sad/SAD-007-decisions-and-traceability.md). Decision maker: owner; approval pending.

[Español](../es/adr/ADR-008-transactions-history.md)
