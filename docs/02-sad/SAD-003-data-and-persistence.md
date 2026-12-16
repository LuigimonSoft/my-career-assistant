# SAD-003 — Data and persistence

Version: 0.1.0 | Status: Merged baseline — PR #3

## Storage boundary
SQLite local, PostgreSQL future multiuser. Repository and unit-of-work ports express domain operations, not SQL or ORM types. Evaluate rquery-orm SQLite support via proof of concept: migrations, transactions, foreign keys, unique constraints, parameter binding, concurrency, rollback and type conversions. If gaps remain, extend ORM or use a temporary adapter subject to owner approval.
## Logical model
Separate candidate facts, resume versions, source postings, observations, canonical vacancy identities, evidence, application routes, applications, stage history, interviews, contacts and audit records. Many-to-many relationships use explicit relations. No claim of 5NF until DBD demonstrates candidate keys, functional/multivalued/join dependencies and lossless decomposition. Historical submitted resume snapshots are immutable; user deletion/privacy semantics must be specified without silently changing historical references.
## Transactions and concurrency
Enable SQLite foreign keys per connection; evaluate WAL and bounded busy retries. One transaction for related state and audit updates; no remote call inside write transaction. Enforce uniqueness of observation idempotency keys and recheck candidate identity before commit. Optimistic versions for conflicting updates. Use UTC instants plus original zone where scheduling matters. Versioned migrations, backup before destructive migration, recovery tests. PostgreSQL must preserve contract semantics, not necessarily identical SQL.
## Offline
Profile management, resume editing, applications, interview preparation and notes work without network (RNF-01). Persist before acknowledgement; network-only search/AI fail explicitly without losing edits. Future synchronization uses explicit ownership, versions and conflict resolution; not part of MVP.

[Español](../es/02-sad/SAD-003-data-and-persistence.md)

History: 0.1.0 — 2026-12-16, PR #3 (merged; status updated in governance review, no requirement change).
