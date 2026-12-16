# SAD-000 — Software architecture

Version: 0.2.0 | Status: merged baseline; documentation revision pending

## Scope and drivers
Baseline: [MVP-001](../00-mvp/MVP-001-scope.md), [PRD](../01-prd/PRD-000-product-requirements.md), [ENG-010](../10-engineering/ENG-010-quality-gates.md). The MVP is a local desktop application; web, mobile and synchronization are future deployment targets, not delivered capabilities.
## Architectural style
Proposed modular monolith with DDD bounded contexts, Clean Architecture and hexagonal ports/adapters. Domain owns invariants; application orchestrates use cases; infrastructure implements ports; presentation invokes application commands through Tauri IPC. Domain must not depend on Tauri, Tokio, database drivers or UI. Native runtime uses Tokio; browser WASM uses browser-compatible async facilities, not native Tokio I/O.
## Views
The companion documents provide context/container/component views, deployment, data, JDE/JISI, cross-cutting concerns and verification. These are design proposals; no implementation is implied.
## Decisions
See SAD-007 for proposed ADRs, risks and requirement mapping. Open provider, export format, AI vendor, ORM compatibility, license and platform validation sequence remain unresolved.

## Documents
- [Context and containers](SAD-001-context-and-containers.md)
- [Domain and components](SAD-002-domain-and-components.md)
- [Data and persistence](SAD-003-data-and-persistence.md)
- [Job discovery and identity](SAD-004-discovery-and-identity.md)
- [Cross-cutting services](SAD-005-cross-cutting-services.md)
- [Runtime and quality](SAD-006-runtime-and-quality.md)
- [Decisions and traceability](SAD-007-decisions-and-traceability.md)

[Español](../es/02-sad/SAD-000-software-architecture.md)

History: 0.1.0 — 2026-12-16, PR #3 (merged); 0.2.0 — 2026-12-16, governance revision pending approval. License: provisional proprietary.
