# BSD-001 — Career profile

Version: 0.2.0 | Status: merged baseline revision — approval pending

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-01-001 — Save confirmed facts

- Requirement: RF-01-001
- Rules: BR-01
- Acceptance: AC-01
- Precondition: Candidate has a local profile.
- Input and action: candidate enters experience, education, skills and languages.
- Outcome: valid confirmed facts are stored and can be read after restart.
- Alternative/error: invalid dates or missing required fields are rejected without partial writes.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Save confirmed facts
  @BDD-01-001-01
  Scenario: Primary outcome
    Given Candidate has a local profile
    When candidate enters experience, education, skills and languages
    Then valid confirmed facts are stored and can be read after restart
  @BDD-01-001-02
  Scenario: Reject reversed employment dates
    Given the candidate has a local profile
    When the candidate enters a start date of 2025-06-01 and an end date of 2024-06-01
    Then the experience is rejected and no partial record is saved
```

## BEH-01-002 — Correct or delete facts

- Requirement: RF-01-002
- Rules: —
- Acceptance: AC-08
- Precondition: a profile fact is referenced by a submitted resume.
- Input and action: candidate requests correction or deletion and confirms dependency warning.
- Outcome: profile changes while submitted snapshot stays unchanged under the current retention policy.
- Alternative/error: cancelling warning leaves records unchanged; privacy erasure policy remains open.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Correct or delete facts
  @BDD-01-002-01
  Scenario: Primary outcome
    Given a profile fact is referenced by a submitted resume
    When candidate requests correction or deletion and confirms dependency warning
    Then profile changes while submitted snapshot stays unchanged under the current retention policy
  @BDD-01-002-02
  Scenario: Cancel deletion of a referenced fact
    Given a profile fact is referenced by a submitted resume
    When the candidate requests deletion of the referenced fact and cancels the dependency warning
    Then the profile and submitted resume remain unchanged
```

[Español](../es/03-behavior/BSD-001-profile.md)

History: 0.1.0 — 2026-12-16, PR #4 merged; 0.2.0 — concrete scenarios, review pending.
