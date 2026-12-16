# ADR-003 — Persistence contracts

Status: Proposed | Recorded: 2026-12-16 | Specific approval: pending

## Context and problem statement
Offline SQLite and future PostgreSQL must preserve domain semantics.

## Decision drivers
Approved requirements, architecture boundaries, verifiability and technical risk.

## Considered options
- Repository and unit-of-work ports; SQLite local and PostgreSQL future.
- Direct SQL in use cases.

## Proposed decision outcome
Repository and unit-of-work ports; SQLite local and PostgreSQL future.

## Consequences
Adapters remain replaceable; contract parity needs tests.

## Confirmation
Run repository contract tests on each available adapter.

## References
SAD-003; [SAD register](../02-sad/SAD-007-decisions-and-traceability.md). Decision maker: owner; approval pending.

[Español](../es/adr/ADR-003-persistence-contracts.md)
