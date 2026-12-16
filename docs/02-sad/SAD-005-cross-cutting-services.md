# SAD-005 — Cross-cutting services

Version: 0.1.0 | Status: Merged baseline — PR #3

## Errors and localization
Propose stable six-digit TMMSSS numeric codes: T category, MM registered module, SSS sequence. Categories: 1 domain, 2 warning, 3 information, 4 success, 5 infrastructure, 6 security, 7 validation. Registry must prevent reuse and distinguish module IDs from PRD capability IDs. Typed internal errors map to safe boundary DTO (code, message key, safe arguments, correlation ID); no raw SQL/provider messages. Localize EN/ES/FR using explicit supported preference then ordered system/browser preferences, exact/base language and English fallback. Regional formatting separate from message language.
## Diagnostics and audit
Structured tracing in native process, correlation IDs across IPC/use case/provider, levels and bounded local log rotation. Do not log CV text, notes, phone/email, tokens or raw provider bodies. Audit material state changes separately, transactionally where state changes; record IDs/action/time, minimize personal payload. Telemetry off by default; remote reporting requires separate consent.
## Security and privacy
Threat boundaries: untrusted webview/IPC, imported files and provider text, local filesystem, optional AI. Validate sizes, schemas and paths; constrain Tauri permissions and CSP; sanitize rendered external text; use OS credential store; TLS for remote services. AI is optional, requires informed consent before sending minimal candidate data, treats external text as data not instructions, returns editable suggestions only. No silent submissions. Local database encryption/backup retention policy remains an open decision; do not claim encrypted storage.
## Accessibility
Keyboard access, visible focus, accessible labels and non-color-only status indicators for essential workflows. Validate on supported desktop platforms.

[Español](../es/02-sad/SAD-005-cross-cutting-services.md)

History: 0.1.0 — 2026-12-16, PR #3 merged; status updated, no requirement change.
