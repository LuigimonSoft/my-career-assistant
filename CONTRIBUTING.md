# Contributing to MCA

Work on review branches. Never merge to main without explicit owner approval. Draft pull requests hold unapproved specifications. Each change must reference its requirement, behavior, method and applicable test identifiers.

Use specification-driven development, DDD, SOLID, Clean Code, TDD (red/green/refactor) and BDD (Gherkin). Define contracts before implementation. Keep SQLite and PostgreSQL behavior equivalent; justify 5NF using candidate keys and dependencies.

Quality gates: rustfmt, Clippy, unit/contract/integration/BDD tests, coverage, dependency audit and SonarQube Cloud when configured. See docs/10-engineering/ENG-010-quality-gates.md.

Public repository: use synthetic fixtures, never publish personal information, real CVs, credentials, tokens or diagnostic logs. Provisional proprietary license applies; see LICENSE.

## Documentation language
See the [central language policy](docs/README.md#language-policy).

[Español](docs/es/CONTRIBUTING.md)
