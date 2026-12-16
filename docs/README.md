# MCA documentation

Status: draft. Changes require owner approval before merge into main.

## Reading order
1. [MVP scope](00-mvp/MVP-001-scope.md)
2. [PRD — product requirements](01-prd/PRD-000-product-requirements.md)
3. [SAD — software architecture](02-sad/SAD-000-software-architecture.md)
4. [BSD — behavior and Gherkin scenarios](03-behavior/BSD-000-behavior-specification.md)
5. DBD — relational design and 5NF proof (planned)
6. TDD-SPEC — components, properties, functions and methods (planned)
7. TSD — test specifications (planned)
8. ICD — interfaces (planned)
9. RTM — traceability (planned)
10. IMP — implementation plan (planned)

## Engineering
- [Quality gates and SonarQube](10-engineering/ENG-010-quality-gates.md)
- [Contribution process](../CONTRIBUTING.md)
- [Agent instructions](../AGENTS.md)

All documentation is Markdown.

## Language policy
English is the canonical documentation language. Maintain a Spanish translation in `docs/es/` for every Markdown document, mirroring paths under `docs/` (root documents are mirrored directly under `docs/es/`, with the root README named `PROJECT-README.md` to avoid collision with the documentation index). Keep document IDs, versions, approval status, code identifiers and technical contracts identical. Update both languages in the same pull request; English prevails if discrepancies arise. Application localization remains independent (EN/ES/FR).

[Español](es/README.md)
