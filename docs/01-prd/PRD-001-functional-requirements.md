# PRD-001 — Functional requirements

Version: 0.1.0 | Status: Merged baseline — PR #2

IDs are grouped by MVP capability; verification scenarios will be expanded in BSD/TSD.

## MVP-F01 — Profile

| ID | Requirement |
|---|---|
| RF-01-001 | Create and edit professional experience, education, skills and languages; retain user-confirmed facts. |
| RF-01-002 | Allow correction and deletion of profile records; warn about dependent resume versions without silently changing submitted snapshots. |

## MVP-F02 — Resume and ATS

| ID | Requirement |
|---|---|
| RF-02-001 | Create and edit a resume from profile facts; support job-specific variants and explicit user review. |
| RF-02-002 | Version and export resumes in a supported format; preserve the exact submitted version. |
| RF-02-003 | Report estimated ATS compatibility, missing keywords and formatting concerns with explanations, without promising ATS passage. |

## MVP-F03 — JDE

| ID | Requirement |
|---|---|
| RF-03-001 | Search at least one authorized provider using user-defined criteria; allow manual import. |
| RF-03-002 | Normalize postings while preserving source, external identifier when available, URL, original facts and observation timestamp. |
| RF-03-003 | Report provider-specific errors and partial results; retry safely without creating duplicates. |

## MVP-F04 — JISI

| ID | Requirement |
|---|---|
| RF-04-001 | Identify canonical vacancies across sources using evidence beyond title alone; retain each posting separately. |
| RF-04-002 | Expose ambiguous matches for human review; support reversible merge and split with audit history. |
| RF-04-003 | Identify a likely original source with evidence and uncertainty; distinguish employer, direct publisher and competing agencies. |
| RF-04-004 | Compare direct and agency routes using known compensation, terms and provenance; display missing or conflicting facts explicitly. |
| RF-04-005 | Repeated ingestion of the same observation must be idempotent; preserve changed observations and provenance. |

## MVP-F05 — Matching

| ID | Requirement |
|---|---|
| RF-05-001 | Explain profile-to-vacancy fit, mandatory requirement gaps and unknown information; allow user review without automatic rejection. |

## MVP-F06 — Companies and contacts

| ID | Requirement |
|---|---|
| RF-06-001 | Manage organizations and recruiter contacts with phone/email channels and relationships to vacancies or applications. |

## MVP-F07 — Applications

| ID | Requirement |
|---|---|
| RF-07-001 | Create an application referencing a vacancy and selected application route; prevent accidental duplicates while allowing distinct legitimate routes. |
| RF-07-002 | Configure stages and record stage transitions with timestamps and historical submitted resume references. |

## MVP-F08 — Interviews and calendar

| ID | Requirement |
|---|---|
| RF-08-001 | Schedule, reschedule and cancel interviews with stage, type, participants, timezone and status. |
| RF-08-002 | Provide local reminders and retain interview history; make missed or failed reminders visible where detectable. |

## MVP-F09 — Preparation

| ID | Requirement |
|---|---|
| RF-09-001 | Prepare editable pitches, technical and behavioral questions, answers and notes tied to an interview or vacancy. |
| RF-09-002 | Offer optional AI assistance with consent and human review; maintain manual alternatives and never fabricate candidate experience. |

## MVP-F10 — Follow-up

| ID | Requirement |
|---|---|
| RF-10-001 | Record manual communications, notes, follow-up actions and interview feedback with contextual links. |
| RF-10-002 | Show basic application and interview metrics derived from stored records, with date range and defined denominators. |

## MVP-F11 — Foundations

| ID | Requirement |
|---|---|
| RF-11-001 | Return stable numeric error codes and localized safe messages; separate technical diagnostic details. |
| RF-11-002 | Record structured redacted logs and audit history for material state changes. |
| RF-11-003 | Support EN/ES/FR, detect system/browser locale, honor supported explicit preference and fall back to English. |

[Español](../es/01-prd/PRD-001-functional-requirements.md)

History: 0.1.0 — 2026-12-16, PR #2 (merged; status updated in governance review, no requirement change).
