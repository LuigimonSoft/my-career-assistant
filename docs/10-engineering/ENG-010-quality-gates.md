# ENG-010 — Quality gates

Status: merged baseline; documentation revision pending. SonarQube adoption requested by owner; thresholds proposed.

## Policy
MCA remains public to facilitate free code analysis. Evaluate SonarQube Cloud Free/OSS eligibility and Rust analyzer availability for the selected plan. The provisional proprietary license applies; public visibility does not establish an open-source license. Configure the project and credentials outside Git. Do not commit tokens.

## Proposed gates
- rustfmt and Clippy pass (warnings denied for project code, documented exceptions).
- Unit, BDD, integration and contract tests pass.
- New-code coverage >= 80%; domain target 95%, application 90% (proposed, measured separately).
- New-code duplication <= 3% where supported.
- No new blocker/critical issues; security hotspots reviewed; reliability, security and maintainability ratings A on new code where supported.
- Cargo Audit/Deny checks pass or have approved documented exceptions.
- SQLite/PostgreSQL contracts pass when adapters exist.
- Message IDs unique; EN/ES/FR catalogs complete; no sensitive logs.
- Owner approval and successful required checks before merge.

## CI integration
Use GitHub Actions with pinned reviewed dependencies. Generate Rust coverage using cargo-llvm-cov; verify supported SonarQube Rust coverage report format and analyzer features with a minimal proof of concept. Use least-privilege permissions and secure secrets; untrusted fork PRs must not receive secrets. Configure required status checks only after a successful baseline. Do not claim analysis is configured until the first scan succeeds.

## References
- https://www.sonarsource.com/open-source-editions/
- https://docs.sonarsource.com/sonarqube-cloud/administering-sonarcloud/managing-subscription/subscription-plans

## Status
No application code, CI workflow, SonarQube project key or scan results are available yet.

[Español](../es/10-engineering/ENG-010-quality-gates.md)

History: 0.1.0 — 2026-12-16, PR #1 (merged); 0.2.0 — 2026-12-16, governance revision pending approval. License: provisional proprietary.
