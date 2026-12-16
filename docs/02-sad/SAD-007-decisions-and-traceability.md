# SAD-007 — Decisions and traceability

Version: 0.2.0 | Status: merged baseline; documentation revision pending

## Proposed ADR register
| ID | Decision | Alternative / consequence |
|---|---|---|
| [ADR-001](../adr/ADR-001-modular-monolith.md) | Modular monolith, hexagonal boundaries | Microservices deferred; simpler local deployment, enforce boundaries in CI. |
| [ADR-002](../adr/ADR-002-tauri-leptos-tokio.md) | Tauri IPC + Leptos WASM, native Tokio | Native UI alternative; validate platform bridge and browser-safe async. |
| [ADR-003](../adr/ADR-003-persistence-contracts.md) | SQLite local, repository contracts for PostgreSQL | Direct SQL in use cases rejected; adapter compatibility work. |
| [ADR-004](../adr/ADR-004-rquery-orm-poc.md) | rquery-orm proof of concept before adoption | Extend ORM or temporary adapter if gaps; owner approval. |
| [ADR-005](../adr/ADR-005-jde-jisi-boundaries.md) | Separate JDE acquisition and JISI identity | Single flattened job table rejected; provenance and review complexity. |
| [ADR-006](../adr/ADR-006-errors-logs-i18n.md) | Typed numeric errors, structured logs, EN/ES/FR | Raw errors rejected; maintain catalog and registry. |
| [ADR-007](../adr/ADR-007-optional-ai.md) | Optional consented AI, manual fallback | Mandatory AI rejected; no remote dependency for offline core. |
| [ADR-008](../adr/ADR-008-transactions-history.md) | Explicit transaction boundaries and immutable submitted snapshots | Untracked overwrite rejected; deletion policy unresolved. |
All ADRs proposed, not implementation approvals. Individual MADR records are maintained in the [ADR index](../adr/README.md).
## Traceability
| Requirement | SAD coverage |
|---|---|
| RF-01-001, RF-01-002, RF-02-001, RF-02-002, RF-02-003 | SAD-002, SAD-003 |
| RF-03-001, RF-03-002, RF-03-003, RF-04-001, RF-04-002, RF-04-003, RF-04-004, RF-04-005, RF-05-001 | SAD-002, SAD-004 |
| RF-06-001, RF-07-001, RF-07-002, RF-08-001, RF-08-002, RF-09-001, RF-09-002, RF-10-001, RF-10-002 | SAD-002, SAD-003, SAD-005, SAD-006 |
| RF-11-001, RF-11-002, RF-11-003 | SAD-005 |
| RNF-01, RNF-02, RNF-03 | SAD-003 |
| RNF-04, RNF-05, RNF-06, RNF-07, RNF-10 | SAD-005 |
| RNF-08, RNF-09, RNF-11 | SAD-001, SAD-002, SAD-006 |
| RNF-12 | SAD-004, SAD-006 |
## Risks and next steps
ORM gaps -> proof of concept; identity false merges -> review/evidence/reversible correction; provider restrictions -> authorized/manual ingestion; offline reminders -> platform proof; AI privacy -> consent/minimization; translation drift -> semantic bilingual review, not IDs alone. Next BSD expands behavior, DBD proves 5NF, TDD-SPEC defines exact methods/properties, TSD defines executable verification, RTM completes bidirectional traceability.

[Español](../es/02-sad/SAD-007-decisions-and-traceability.md)

History: 0.1.0 — 2026-12-16, PR #3 (merged); 0.2.0 — 2026-12-16, governance revision pending approval. License: provisional proprietary.
