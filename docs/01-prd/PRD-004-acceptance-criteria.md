# PRD-004 — Acceptance criteria

Version: 0.1.0 | Status: Merged baseline — PR #2

Product acceptance scenarios, not executed tests. BSD/TSD will complete negative cases and detailed traceability; RNFs also have verification in PRD-002.

| ID | Requirements | Scenario |
|---|---|---|
| AC-01 | RF-01-001, RF-02-001, RF-02-002, RF-02-003 | Given a synthetic profile, when a CV is tailored and exported, then facts remain truthful, ATS estimates are explained and a distinct version is stored. |
| AC-02 | RF-03-001, RF-03-002, RF-03-003, RF-04-001, RF-04-005 | Given two source postings of one vacancy, when imported and retried, then one canonical vacancy and separate postings remain, without duplicate observations. |
| AC-03 | RF-04-002, RF-04-003, RF-04-004 | Given uncertain identity and competing agencies, when reviewing evidence and correcting a match, then uncertainty, distinct agencies, known terms and audit history are preserved. |
| AC-04 | RF-05-001, RF-06-001, RF-07-001, RF-07-002 | Given a matched vacancy and recruiter, when applying via a selected route and changing stage, then fit explanation, contact, route, CV version and stage history remain accessible. |
| AC-05 | RF-08-001, RF-08-002, RF-09-001, RF-10-001, RF-10-002 | Given an application, when scheduling/rescheduling an interview and recording preparation and feedback, then history, reminders, notes and metrics reflect the records. |
| AC-06 | RF-09-002, RF-11-002, RNF-04, RNF-06 | Given denied AI consent, when preparing an interview, then manual preparation works, no candidate data is sent and logs contain no private payload. |
| AC-07 | RF-11-001, RF-11-003, RNF-07 | Given EN/ES/FR and unsupported locales, when the same error occurs, then the code is unchanged, messages localized and English fallback works. |
| AC-08 | RNF-01, RNF-03, RF-01-002 | Given offline local edits, when restarting and injecting a failed write, then committed changes persist, failed changes roll back and historical snapshots remain intact. |

[Español](../es/01-prd/PRD-004-acceptance-criteria.md)

History: 0.1.0 — 2026-12-16, PR #2 (merged; status updated in governance review, no requirement change).
