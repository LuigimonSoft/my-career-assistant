# BSD-001 — Career profile

Version: 0.1.0 | Status: Draft — review required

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
  Scenario: Alternative or failure
    Given Candidate has a local profile
    When the described alternative or failure condition occurs
    Then invalid dates or missing required fields are rejected without partial writes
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
  Scenario: Alternative or failure
    Given a profile fact is referenced by a submitted resume
    When the described alternative or failure condition occurs
    Then cancelling warning leaves records unchanged; privacy erasure policy remains open
```

[Español](../es/03-behavior/BSD-001-profile.md)
