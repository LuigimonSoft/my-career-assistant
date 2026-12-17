# ADR-009 — Temporary persistence adapters

Status: Accepted as development direction by owner; record under review. Date: 2026-12-16.

## Context
SQLite is absent in the reviewed rquery-orm version; another team is working on [Issue #6](https://github.com/LuigimonSoft/rquery-orm/issues/6).

## Options
Wait for ORM; couple MCA directly to rusqlite; or retain application ports with interchangeable adapters.

## Decision
Continue with application ports, in-memory test adapter and temporary SQLite reference adapter. Do not replace the final ORM choice or claim the temporary adapter is production-ready. Do not expose driver types in domain or application.

## Consequences
Parallel development and driver-independent tests; cost of maintaining adapters and contracts. Experimental schema is not the final DBD.

## Confirmation and exit
Define DBD, technical design and tests before the vertical slice. Run shared contracts in memory and SQLite according to capabilities; real persistence and migrations require a real engine. Integrate a reviewed ORM version only after checking contracts, existing data, migration/rollback and applicable PostgreSQL parity. Retire temporary adapter after explicit acceptance. These ports are not implemented yet.

References: ADR-003, ADR-004, ENG-012.

[Español](../es/adr/ADR-009-temporary-persistence-adapters.md)
