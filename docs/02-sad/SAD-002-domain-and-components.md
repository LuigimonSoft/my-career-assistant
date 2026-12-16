# SAD-002 — Domain and components

Version: 0.1.0 | Status: Merged baseline — PR #3

## Bounded contexts and ownership
| Context | Owns | Requirements |
|---|---|---|
| Profile | Candidate facts and revisions | RF-01-001, RF-01-002 |
| Resume/ATS | Resume versions, exports, analysis | RF-02-001, RF-02-002, RF-02-003 |
| Discovery (JDE) | Provider queries, runs, normalized observations | RF-03-001, RF-03-002, RF-03-003 |
| Identity (JISI) | Canonical vacancies, evidence, posting links and route comparisons | RF-04-001, RF-04-002, RF-04-003, RF-04-004, RF-04-005 |
| Matching | Explainable fit assessments | RF-05-001 |
| Relationships | Organizations, contacts and channels | RF-06-001 |
| Applications | Application route, stage history, submitted resume reference | RF-07-001, RF-07-002 |
| Interviews | Schedule, participants, reminders, history | RF-08-001, RF-08-002 |
| Preparation | Pitches, questions, notes, AI suggestions | RF-09-001, RF-09-002 |
| Follow-up | Communications, feedback, actions, metrics | RF-10-001, RF-10-002 |
| Foundations | Errors, diagnostics, audit and locale services | RF-11-001, RF-11-002, RF-11-003 |
## Proposed workspace
`apps/desktop` (Tauri composition root), `apps/ui` (Leptos WASM), `crates/mca-contracts` (serializable boundary DTOs), `crates/mca-domain` (context modules), `crates/mca-application` (use cases and ports), `crates/mca-persistence` (adapters), `crates/mca-jde` (provider adapters), `crates/mca-jisi` (identity policy implementation), `crates/mca-platform` (OS adapters). JISI invariants belong to domain; its policy crate implements domain/application ports, not a second source of truth.
## Dependency rule
UI depends on contracts only. Native composition depends on application and adapters. Application depends on domain and contracts; infrastructure depends on application ports and domain types. Cross-context writes go through owning services; references use typed IDs. Application orchestrates atomic cross-context operations; no circular crate dependencies. Exact methods and properties belong in TDD-SPEC.

[Español](../es/02-sad/SAD-002-domain-and-components.md)

History: 0.1.0 — 2026-12-16, PR #3 (merged; status updated in governance review, no requirement change).
