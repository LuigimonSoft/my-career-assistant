# ADR-004 — rquery-orm proof of concept

Status: Proposed | Recorded: 2026-12-16 | Specific approval: pending

## Context and problem statement
SQLite support has not been demonstrated.

## Decision drivers
Approved requirements, architecture boundaries, verifiability and technical risk.

## Considered options
- Validate rquery-orm before production adoption.
- Extend ORM or temporary adapter if gaps remain, subject to approval.

## Proposed decision outcome
Validate rquery-orm before production adoption.

## Consequences
Avoid premature dependency commitment; prototype effort.

## Confirmation
Verify migrations, transactions, FK, binding, types, concurrency, rollback and Tokio integration.

## References
SAD-003; [SAD register](../02-sad/SAD-007-decisions-and-traceability.md). Decision maker: owner; approval pending.

[Español](../es/adr/ADR-004-rquery-orm-poc.md)
