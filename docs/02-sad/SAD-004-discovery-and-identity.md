# SAD-004 — Job discovery and identity

Version: 0.1.0 | Status: Merged baseline — PR #3

## JDE pipeline
Authorized provider port -> rate-limited cancellable retrieval -> normalize -> persist observation via JISI use case -> return per-provider outcome. Manual import follows same normalization path. Keep original source URL, external ID if present, timestamp, source facts and provenance. Distinguish missing from empty values. Provider failure must not discard successful results. No LinkedIn/Indeed automation assumed.
## JISI pipeline
```mermaid
flowchart TD
 A[Normalized observation] --> B{Already processed?}
 B -->|Yes| C[Return existing outcome]
 B -->|No| D[Find candidate vacancies]
 D --> E[Evaluate evidence and conflicts]
 E --> F{Decision}
 F -->|Confident match| G[Link posting]
 F -->|Distinct| H[Create canonical vacancy]
 F -->|Ambiguous| I[Persist review item]
 G --> J[Atomic persistence and audit]
 H --> J
 I --> J
```
Identity evidence includes employer/requisition reference, location, title, description and dates where available; title alone never suffices. Proposed thresholds must be calibrated against synthetic labeled fixtures and reviewed; no invented confidence accuracy. Keep canonical vacancy separate from source posting and observation version. A review item may exist without confirmed canonical identity. Merge/split must preserve prior decisions, posting links and application references; ambiguous corrections require user confirmation.
## Origin and agencies
Track publisher, employer and recruitment agency as distinct roles; original source is an evidence-backed hypothesis, not guaranteed by earliest observation. Compare known salary/terms with currency, period and provenance; unknown/conflicting facts remain explicit. No automatic selection or application. Matching consumes canonical vacancy plus evidence and mandatory gaps, not provider duplicates.
## Verification
RF-03-001, RF-03-002, RF-03-003, RF-04-001, RF-04-002, RF-04-003, RF-04-004, RF-04-005, RF-05-001. Test duplicate retries, concurrent ingestion, same-title different jobs, ambiguous matches, conflicting agencies, reversible correction and partial provider failure.

[Español](../es/02-sad/SAD-004-discovery-and-identity.md)

History: 0.1.0 — 2026-12-16, PR #3 (merged; status updated in governance review, no requirement change).
