# ENG-012 — SQLite proof of concept

Version: 0.1.0 | Status: Proposed — execution pending

## Finding
Reviewed rquery-orm source (master branch, src/db.rs and Cargo.toml) exposes only SQL Server and PostgreSQL. SQLite is unsupported. PostgreSQL connection accepts invalid certificates/hostnames and allows a non-TLS fallback; fix before remote production.

## Control experiment
Use rusqlite with bundled SQLite and Tokio spawn_blocking exclusively in experiments/sqlite-persistence. This is not an rquery-orm implementation or an approved production adapter. The ORM repository is unchanged. The minimal synthetic schema is not the final DBD or a 5NF proof.

## Verification
RF-01-001, RNF-01, RNF-02, RNF-03, RNF-08, ADR-004.
- Repeatable migration and reads after closing/reopening connections.
- Parameters, uniqueness, foreign keys, rollback and name validation.
- Two concurrent writes through Tokio.
- Run cargo test --workspace on Linux, macOS and Windows. Results pending; full process restart, PostgreSQL parity, UI integration and ORM are not verified.
- Subsequently test SQLite dialect, parameter placeholders, type conversion, row mapping, CRUD, migrations and transactions in rquery-orm; reuse contract tests. Review license and dependencies before adoption.

[Español](../es/10-engineering/ENG-012-sqlite-poc.md)
