# ENG-011 — Documentation governance

Version: 0.1.0 | Status: Proposed — review required

Language policy: [index](../README.md#language-policy).

- Each requirement obligation needs observable behavior and verification; no generic Gherkin placeholders.
- Review EN/ES semantic equivalence, IDs, references, links, versions and statuses.
- Record changes and approval PRs in [changelog](../../CHANGELOG.md). Increment versions for semantic changes; independent of product releases. Proposed ADRs are not automatically accepted by merge.
- Record individual ADRs in MADR format; preserve superseded decisions.
- Next technical validation: rquery-orm/SQLite PoC for connections, types, FK, migrations, transactions, rollback, concurrency and Tokio; then profile → save → restart → read vertical slice, with minimal specification and tests before code. Revise documents using evidence.
- Initial CI checker uses Python standard library for file links, translation pairing, ID parity, version parity and generic Gherkin placeholders. A Rust validator and full syntax/reference/status checks remain planned; human review is required for semantics and coverage. CI execution must be confirmed separately.

[Español](../es/10-engineering/ENG-011-documentation-governance.md)
