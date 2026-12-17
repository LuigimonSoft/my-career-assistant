# ENG-012 — SQLite proof of concept

Version: 0.2.0 | Status: In review — test rerun pending

## Finding
Reviewed rquery-orm source (master branch, src/db.rs and Cargo.toml) exposes only SQL Server and PostgreSQL. SQLite is unsupported. PostgreSQL connection accepts invalid certificates/hostnames and allows a non-TLS fallback; fix before remote production.

## Control experiment
Use rusqlite with bundled SQLite and Tokio spawn_blocking exclusively in experiments/sqlite-persistence. This is not an rquery-orm implementation or an approved production adapter. The ORM repository is unchanged. The minimal synthetic schema is not the final DBD or a 5NF proof.

## Verification
RF-01-001, RNF-01, RNF-02, RNF-03, RNF-08, ADR-004.
- Repeatable migration and reads after closing/reopening connections.
- Parameters, uniqueness, foreign keys, rollback and name and skill validation (including Unicode whitespace). Rollback is tested with a genuine DB failure independent of validation.
- Two concurrent writes through Tokio.
- Run cargo test --workspace on Linux, macOS and Windows. Initial CI passed on all three systems; rerun after blank-skill validation correction. full process restart, PostgreSQL parity, UI integration and ORM are not verified.
- Subsequently test SQLite dialect, parameter placeholders, type conversion, row mapping, CRUD, migrations and transactions in rquery-orm; reuse contract tests. Review license and dependencies before adoption.

## Agreed temporary strategy
While the ORM team implements [rquery-orm Issue #6](https://github.com/LuigimonSoft/rquery-orm/issues/6), MCA continues with application-owned persistence ports, an in-memory test adapter and a rusqlite SQLite reference adapter. This experiment does not yet implement the final ports. Do not invent future ORM APIs or expose driver types in domain/use cases. DBD and first vertical-slice technical specifications precede implementation. Adapters must run shared contracts; memory tests do not replace real persistence and migration tests. Final integration requires a reviewed ORM version, data compatibility, migration/rollback tests and contract parity. Reference adapter not approved for production. See [ADR-009](../adr/ADR-009-temporary-persistence-adapters.md).

[Español](../es/10-engineering/ENG-012-sqlite-poc.md)
