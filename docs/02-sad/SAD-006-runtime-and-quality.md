# SAD-006 — Runtime and quality

Version: 0.1.0 | Status: Merged baseline — PR #3

## Runtime and delivery
Native Tokio runtime owns async provider calls and scheduling; use bounded concurrency, timeouts, cancellation and backoff with jitter; isolate blocking file/database work on appropriate workers. Tauri commands return typed outcomes. Local reminders are best effort subject to OS permissions and running state; report detectable failures; do not promise delivery while application is closed until platform adapter validated.
## Proposed measurable budgets
Reference fixture: 10,000 postings, 1,000 applications, 100 resume versions; reference hardware proposed 4 cores, 8 GB RAM, SSD. Warm local list/query p95 <= 300 ms, local edit acknowledgement p95 <= 500 ms, cold startup <= 3 s; measure release build, 100 local operations after 10 warmups and 10 cold starts (report max cold startup). Provider request timeout 30 s, max 4 concurrent requests per provider subject to stricter limits; cancellation stops new requests within 1 s, committed writes remain valid. All are proposed targets, not measurements; revise after prototype and owner approval.
## Quality and test architecture
Domain unit tests without database; application tests use fakes and injected clock/ID generator; repository contract suites SQLite and PostgreSQL when available; integration tests exercise migrations/rollback/concurrency; BDD covers product behavior; UI/IPC tests validate contracts, keyboard and error localization. SonarQube Cloud, rustfmt, Clippy, coverage and dependency audit per ENG-010. No runtime tests or scan performed.
## Deployment
Desktop release packages and signing/notarization strategy require platform proof. macOS-first validation proposed; Windows/Linux remain targets. GitHub Actions matrix planned; secrets never in repository. Web/multiuser, mobile and sync deferred.

[Español](../es/02-sad/SAD-006-runtime-and-quality.md)

History: 0.1.0 — 2026-12-16, PR #3 merged; status updated, no requirement change.
