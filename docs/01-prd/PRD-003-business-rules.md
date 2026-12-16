# PRD-003 — Business rules

Version: 0.1.0 | Status: Merged baseline — PR #2

| ID | Requirements | Rule |
|---|---|---|
| BR-01 | RF-01-001, RF-02-001, RF-09-002 | Candidate facts must never be invented; AI suggestions require explicit review. |
| BR-02 | RF-02-002, RF-07-002 | Submitted resume snapshots and stage history cannot be silently overwritten. |
| BR-03 | RF-04-001, RF-04-005 | One canonical vacancy may have many source postings; title alone is insufficient; retries are idempotent. |
| BR-04 | RF-04-002, RF-04-003, RF-04-004 | Identity and original-source claims must retain evidence and uncertainty; agency is not automatically employer; unknown terms are not inferred. |
| BR-05 | RF-04-002 | Identity corrections preserve audit history and must not silently orphan applications. |
| BR-06 | RF-07-001 | An application refers to a chosen route; duplicate warnings must not prevent legitimate different routes. |
| BR-07 | RF-08-001 | Interview times retain timezone context; cancellations and rescheduling preserve history. |
| BR-08 | RF-11-001, RF-11-003 | Numeric codes are stable across languages; unsupported locales fall back to English. |
| BR-09 | RF-03-001, RF-03-003 | Provider failure cannot erase successful results or permit unauthorized acquisition. |
| BR-10 | RF-09-002, RF-11-002 | No optional remote AI transfer without consent; logs exclude sensitive payloads. |

[Español](../es/01-prd/PRD-003-business-rules.md)

History: 0.1.0 — 2026-12-16, PR #2 (merged; status updated in governance review, no requirement change).
