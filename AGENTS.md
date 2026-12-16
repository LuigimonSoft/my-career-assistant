# MCA agent instructions

- Read docs/README.md and the approved requirements before coding.
- Work only on the requested review branch. No merge or approval on behalf of the owner.
- Preserve DDD boundaries, Clean/Hexagonal Architecture, SOLID and Clean Code.
- Every relevant component/property/method specification must include exact path, type, visibility, inputs, outputs, invariants, algorithm, errors, logging, dependencies and test IDs.
- Implement tests first; use BDD for observable behavior and contract/integration tests for persistence and concurrency.
- Use typed errors, stable numeric message codes, structured redacted logs and correlation IDs.
- Localize user-facing strings in English, Spanish and French; detect system/browser preferences and fall back to English.
- Never invent career facts or infer confirmed job identity without evidence. Preserve sources and competing agency relationships.
- Respect provider permissions, offline behavior and user privacy. No secrets or real user records in the public repository.
- Record architectural changes as ADR proposals. Do not treat proposed decisions as approved.
- Run applicable quality gates and report actual results, including failures.

## Documentation language
English is the canonical documentation language. Maintain a Spanish translation in `docs/es/` for every Markdown document, mirroring paths under `docs/` (root documents are mirrored directly under `docs/es/`, with the root README named `PROJECT-README.md` to avoid collision with the documentation index). Keep document IDs, versions, approval status, code identifiers and technical contracts identical. Update both languages in the same pull request; English prevails if discrepancies arise. Application localization remains independent (EN/ES/FR).

[Español](docs/es/AGENTS.md)
