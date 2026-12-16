# PRD-002 — Non-functional requirements

Version: 0.1.0 | Status: Merged baseline — PR #2

Unagreed thresholds will be defined in SAD; ENG-010 defines proposed gates, not results.

| ID | Area | Requirement | Planned verification |
|---|---|---|---|
| RNF-01 | Offline | Core local profile, resume editing, applications, interview preparation and notes work without network; network-only features fail explicitly without losing local edits. | Disconnect network, edit and restart; compare saved records; attempt provider search. |
| RNF-02 | Persistence | Use SQLite locally; design logical relations in 5NF and evaluate rquery-orm support and PostgreSQL contract parity before committing adapter design. | Review candidate keys and join dependencies; execute adapter contracts when implemented. |
| RNF-03 | Integrity | Atomic writes for related state and audit changes; reject invalid references; failed operations must not leave partial committed state. | Inject persistence failure and verify rollback and referential constraints. |
| RNF-04 | Privacy | Minimize personal data; disclose external transfers and obtain consent before optional AI sends candidate data; do not publish real fixtures. | Inspect outbound requests with consent denied and granted; review fixtures. |
| RNF-05 | Security | Protect credentials using platform-appropriate secret storage; validate untrusted input; use least privilege and secure transport for remote services. | Threat model review and negative input/secret handling tests. |
| RNF-06 | Observability | Structured logs with correlation IDs and stable error codes; redact personal data and tokens; separate audit trail from diagnostics. | Trigger known errors and inspect captured logs and audit events. |
| RNF-07 | Localization | All user-facing application messages support EN/ES/FR with English fallback; codes remain language-independent; format dates and numbers by locale. | Test supported, regional and unsupported locales and catalog completeness. |
| RNF-08 | Architecture | Use Rust, Tauri, Leptos/WASM and Tokio native async; maintain domain independence from UI and storage; avoid blocking UI. | Review dependency graph and test cancellation/responsiveness; define performance budgets in SAD. |
| RNF-09 | Quality | Apply ENG-010 quality gates, DDD, SOLID, Clean Code, TDD and BDD; trace each requirement to verification. | Inspect CI results and traceability matrix when available. |
| RNF-10 | Accessibility | Essential workflows support keyboard navigation, visible focus and accessible labels; do not rely solely on color. | Manual keyboard and assistive technology checks on supported desktop. |
| RNF-11 | Portability | Desktop targets macOS, Windows and Linux; macOS-first validation remains proposed; design boundaries must not preclude mobile/web or later synchronization. | Review platform-neutral domain and build/test target matrix. |
| RNF-12 | Provider compliance | Only authorized acquisition methods; respect provider quotas and terms; do not assume LinkedIn/Indeed access. | Review authorization and rate-limit/error tests per provider. |

[Español](../es/01-prd/PRD-002-non-functional-requirements.md)

History: 0.1.0 — 2026-12-16, PR #2 (merged; status updated in governance review, no requirement change).
