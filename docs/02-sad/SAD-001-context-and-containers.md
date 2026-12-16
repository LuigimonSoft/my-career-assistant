# SAD-001 — Context and containers

Version: 0.1.0 | Status: Merged baseline — PR #3

## System context
Candidate controls local records. Authorized job providers return listings; optional AI provider receives only approved minimum payload. Recruiters and employers are recorded entities, not MVP system users.
```mermaid
flowchart LR
 U[Candidate] --> UI[Leptos WASM]
 UI -->|Tauri IPC| N[Rust native application]
 N --> DB[(SQLite)]
 N --> J[Authorized job providers]
 N --> A[Optional AI provider]
 N --> K[OS credential store]
```
## Containers and trust boundaries
Webview is untrusted input; typed, allowlisted IPC commands validate all requests. Native process owns persistence, credential access, file exports and networking. SQLite is in the OS application data directory; secrets remain in OS credential storage. External providers are untrusted data sources. No inbound network listener is required for MVP.
## Future topology
Web client uses HTTPS API instead of IPC; proposed Rust server adapter invokes the same application contracts and PostgreSQL adapter with explicit tenant context. Mobile Tauri support requires platform validation. Do not expose SQLite files or share the desktop database over a network.

[Español](../es/02-sad/SAD-001-context-and-containers.md)

History: 0.1.0 — 2026-12-16, PR #3 (merged; status updated in governance review, no requirement change).
