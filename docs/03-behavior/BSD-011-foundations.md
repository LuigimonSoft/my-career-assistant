# BSD-011 — Foundations

Version: 0.2.0 | Status: merged baseline revision — approval pending

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-11-001 — Return safe errors

- Requirement: RF-11-001
- Rules: BR-08
- Acceptance: AC-07
- Precondition: a known failure occurs.
- Input and action: application reports failure across boundary.
- Outcome: stable numeric code, localized safe message and correlation ID are returned; diagnostic details remain separate.
- Alternative/error: unknown internal failure maps to safe fallback without raw SQL or provider payload.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Return safe errors
  @BDD-11-001-01
  Scenario: Primary outcome
    Given a known failure occurs
    When application reports failure across boundary
    Then stable numeric code, localized safe message and correlation ID are returned; diagnostic details remain separate
  @BDD-11-001-02
  Scenario: Redact unexpected internal errors
    Given an unexpected internal failure occurs
    When an unexpected database exception contains raw SQL and is returned to the application boundary
    Then a safe fallback error is returned without raw SQL or provider payload
```

## BEH-11-002 — Audit and diagnose

- Requirement: RF-11-002
- Rules: BR-10
- Acceptance: AC-06
- Precondition: material state change or failure occurs.
- Input and action: application commits or reports failure.
- Outcome: structured diagnostic log is redacted; successful material change has audit record.
- Alternative/error: failed transaction leaves no success audit; no CV, notes, phones, emails or tokens in diagnostics.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Audit and diagnose
  @BDD-11-002-01
  Scenario: Primary outcome
    Given material state change or failure occurs
    When application commits or reports failure
    Then structured diagnostic log is redacted; successful material change has audit record
  @BDD-11-002-02
  Scenario: Redact failed transaction diagnostics
    Given a material state change is in progress
    When a write transaction containing a candidate email fails before commit
    Then no success audit exists and diagnostic logs contain no candidate email or sensitive payload
```

## BEH-11-003 — Select locale

- Requirement: RF-11-003
- Rules: BR-08
- Acceptance: AC-07
- Precondition: system or browser locale preferences are available.
- Input and action: application starts or user sets explicit supported preference.
- Outcome: EN/ES/FR messages follow explicit preference then ordered supported preferences then English fallback; error code unchanged.
- Alternative/error: unsupported locale falls back to English if no supported preference; regional formatting remains separate.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Select locale
  @BDD-11-003-01
  Scenario: Primary outcome
    Given system or browser locale preferences are available
    When application starts or user sets explicit supported preference
    Then EN/ES/FR messages follow explicit preference then ordered supported preferences then English fallback; error code unchanged
  @BDD-11-003-02
  Scenario: Fall back to English
    Given only unsupported locale preferences are configured and no explicit preference exists
    When the application starts with only unsupported locale preferences and no explicit preference
    Then English messages are used and the numeric error code remains unchanged
```

[Español](../es/03-behavior/BSD-011-foundations.md)

History: 0.1.0 — 2026-12-16, PR #4 merged; 0.2.0 — concrete scenarios, review pending.
