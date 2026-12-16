# MVP-001 — Product scope

Version: 0.2.0 | Status: merged baseline — PR #1; documentation revision pending

## Goal
Enable a candidate to complete a real job-search cycle locally, from professional profile to opportunity discovery, application tracking, interview preparation and feedback.

## Scope
| ID | Capability | Minimum acceptance |
|---|---|---|
| MVP-F01 | Career profile | Record and edit experience, education, skills and languages. |
| MVP-F02 | Resume and ATS | Create, tailor, version and export a CV; preserve facts and explain ATS estimates. |
| MVP-F03 | JDE | Search an authorized provider and import manually; support partial provider failure. |
| MVP-F04 | JISI | Preserve source postings, identify likely same vacancies, review ambiguous matches, infer original source with evidence and distinguish employer from competing agencies. |
| MVP-F05 | Matching | Explain profile fit and mandatory requirement gaps. |
| MVP-F06 | Companies and contacts | Store organizations, recruiters and contact channels. |
| MVP-F07 | Applications | Track status, configurable stages, history and submitted resume version. |
| MVP-F08 | Interviews and calendar | Schedule, reschedule and record interviews and local reminders. |
| MVP-F09 | Preparation | Prepare pitches, technical/behavioral questions and notes; optional AI provider with consent and manual alternative. |
| MVP-F10 | Follow-up | Record manual communications, notes, feedback and basic metrics. |
| MVP-F11 | Foundations | Numbered errors, structured redacted logs, audit, EN/ES/FR localization, automatic detection and English fallback. |

## JDE and JISI
JDE (Job Discovery Engine) and JISI (Job Identity & Source Intelligence): see the [glossary](../GLOSSARY.md).
JDE retrieves and normalizes authorized sources; JISI resolves canonical identity, retains source-specific facts and evidence, records uncertainty, and permits correction. Compare direct and agency routes using known terms, compensation and source evidence; unknown facts remain unknown. LinkedIn/Indeed automated access is not assumed. Reprocessing must not create duplicates.

## Platform and constraints
Desktop-first Tauri + Leptos/WASM, shared Rust domain/application, Tokio native async runtime, SQLite local persistence and 5NF logical design. Evaluate rquery-orm SQLite support and PostgreSQL parity. macOS-first validation is proposed; Windows/Linux remain targets. Core local workflows must work without network; discovery and remote AI may require network.

## Exclusions
Cloud multiuser deployment, cross-device sync, mobile release, automatic phone recognition, advanced negotiation, automatic application submission and advanced agency analytics are deferred. Architecture must not preclude them.

## Acceptance
A synthetic candidate can create a profile and resume, import duplicate job postings from two sources without duplicate canonical jobs, preserve agency/source evidence, tailor a CV without invented facts, record an application, schedule an interview, prepare notes and record feedback. Local core operations survive restart and offline use. Error code stays stable across EN/ES/FR. No secret or private data appears in logs. Applicable unit, BDD, contract and integration tests and quality gates pass.

## Open decisions
Confirm platform sequence; select first authorized job provider, CV export format, AI provider, detailed acceptance thresholds and persistence compatibility strategy. No implementation or test execution is claimed by this document.

[Español](../es/00-mvp/MVP-001-scope.md)

History: 0.1.0 — 2026-12-16, PR #1 (merged); 0.2.0 — 2026-12-16, governance revision pending approval. License: provisional proprietary.
