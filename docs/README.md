# MCA documentation

Status is tracked per deliverable; changes require owner approval before merge.

## Documentation status
| Document | Status |
|---|---|
| [MVP](00-mvp/MVP-001-scope.md) | Merged |
| [PRD](01-prd/PRD-000-product-requirements.md) | Merged |
| [SAD](02-sad/SAD-000-software-architecture.md) | Merged |
| [BSD](03-behavior/BSD-000-behavior-specification.md) | Merged |
| DBD, TDD-SPEC, TSD, ICD, RTM, IMP | Planned |
| [SQLite PoC](10-engineering/ENG-012-sqlite-poc.md) | In review |
| Temporary adapters and vertical slice | Planned |
| [Governance](10-engineering/ENG-011-documentation-governance.md) | Merged |

[Glossary](GLOSSARY.md) · [ADRs](adr/README.md) · [Changelog](../CHANGELOG.md)

## Engineering
- [Quality gates and SonarQube](10-engineering/ENG-010-quality-gates.md)
- [Contribution process](../CONTRIBUTING.md)
- [Agent instructions](../AGENTS.md)

All documentation is Markdown.

## Language policy
English is the canonical documentation language. Maintain a Spanish translation in `docs/es/` for every Markdown document, mirroring paths under `docs/` (root documents are mirrored directly under `docs/es/`, with the root README named `PROJECT-README.md` to avoid collision with the documentation index). Keep document IDs, versions, approval status, code identifiers and technical contracts identical. Review semantic parity and each obligation, not just IDs. Update both languages in the same pull request; English prevails if discrepancies arise. Application localization remains independent (EN/ES/FR).

[Español](es/README.md)
