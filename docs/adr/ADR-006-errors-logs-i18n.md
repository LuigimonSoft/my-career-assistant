# ADR-006 — Errors, logs and localization

Status: Proposed | Recorded: 2026-12-16 | Specific approval: pending

## Context and problem statement
Stable errors and privacy-safe diagnostics across EN/ES/FR.

## Decision drivers
Approved requirements, architecture boundaries, verifiability and technical risk.

## Considered options
- Typed numeric codes, redacted structured logs and localized messages.
- Raw provider/database errors.

## Proposed decision outcome
Typed numeric codes, redacted structured logs and localized messages.

## Consequences
Requires registry and catalog maintenance; safe consistent diagnostics.

## Confirmation
Verify code stability, fallback and log redaction.

## References
SAD-005; [SAD register](../02-sad/SAD-007-decisions-and-traceability.md). Decision maker: owner; approval pending.

[Español](../es/adr/ADR-006-errors-logs-i18n.md)
