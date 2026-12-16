# Contributing to MCA

Work on review branches. Never merge to main without explicit owner approval. Draft pull requests hold unapproved specifications. Each change must reference its requirement, behavior, method and applicable test identifiers.

Use specification-driven development, DDD, SOLID, Clean Code, TDD (red/green/refactor) and BDD (Gherkin). Define contracts before implementation. Keep SQLite and PostgreSQL behavior equivalent; justify 5NF using candidate keys and dependencies.

Quality gates: rustfmt, Clippy, unit/contract/integration/BDD tests, coverage, dependency audit and SonarQube Cloud when configured. See docs/10-engineering/ENG-010-quality-gates.md.

Public repository: use synthetic fixtures, never publish personal information, real CVs, credentials, tokens or diagnostic logs. License is pending; public visibility alone is not an open-source license.

## Documentation language
English is the canonical documentation language. Maintain a Spanish translation in `docs/es/` for every Markdown document, mirroring paths under `docs/` (root documents are mirrored directly under `docs/es/`, with the root README named `PROJECT-README.md` to avoid collision with the documentation index). Keep document IDs, versions, approval status, code identifiers and technical contracts identical. Update both languages in the same pull request; English prevails if discrepancies arise. Application localization remains independent (EN/ES/FR).

[Español](docs/es/CONTRIBUTING.md)
