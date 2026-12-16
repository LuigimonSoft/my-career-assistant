# PRD-000 — Product requirements

Version: 0.2.0 | Status: merged baseline; documentation revision pending

## Goal and scope
MCA enables a person to manage a local job-search cycle from profile and resume through discovery, application, interview and follow-up. The user controls decisions; no hiring or ATS passage is guaranteed. Baseline: [MVP-001](../00-mvp/MVP-001-scope.md).

Terminology: [glossary](../GLOSSARY.md), including RF (functional requirement) and BR (business rule).

## Actors
Candidate (primary); authorized job provider and optional AI (external systems); recruiter and employer (recorded entities, not MVP users).

## Priority and exclusions
All MVP RF requirements are mandatory except remote AI availability, which is optional for the user. MVP-001 exclusions remain: multiuser cloud, synchronization, mobile release, caller identification, advanced negotiation, automatic applications and advanced agency analytics.

## Open decisions
Initial authorized job provider, export format, AI provider, ORM compatibility, platform sequence and performance thresholds. LinkedIn/Indeed access is not assumed. RF identifiers in this PR are proposed by MVP capability, not architecture module numbers.

## Documents
- [PRD-001-functional-requirements.md](PRD-001-functional-requirements.md)
- [PRD-002-non-functional-requirements.md](PRD-002-non-functional-requirements.md)
- [PRD-003-business-rules.md](PRD-003-business-rules.md)
- [PRD-004-acceptance-criteria.md](PRD-004-acceptance-criteria.md)

[Español](../es/01-prd/PRD-000-product-requirements.md)

History: 0.1.0 — 2026-12-16, PR #2 (merged); 0.2.0 — 2026-12-16, governance revision pending approval. License: provisional proprietary.
