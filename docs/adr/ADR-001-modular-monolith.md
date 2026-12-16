# ADR-001 — Modular monolith

Status: Proposed | Recorded: 2026-12-16 | Specific approval: pending

## Context and problem statement
The MVP must run locally and keep domain boundaries.

## Decision drivers
Approved requirements, architecture boundaries, verifiability and technical risk.

## Considered options
- Modular monolith with hexagonal ports.
- Microservices or tightly coupled monolith.

## Proposed decision outcome
Modular monolith with hexagonal ports.

## Consequences
Simpler local deployment; requires enforced dependency boundaries.

## Confirmation
Check workspace dependency graph and context ownership.

## References
SAD-002; [SAD register](../02-sad/SAD-007-decisions-and-traceability.md). Decision maker: owner; approval pending.

[Español](../es/adr/ADR-001-modular-monolith.md)
