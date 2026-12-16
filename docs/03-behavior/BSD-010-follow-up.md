# BSD-010 — Follow-up and metrics

Version: 0.2.0 | Status: merged baseline revision — approval pending

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-10-001 — Record follow-up

- Requirement: RF-10-001
- Rules: —
- Acceptance: AC-05
- Precondition: application or interview context exists.
- Input and action: candidate records communication, note, action or feedback.
- Outcome: record is linked to context and retrievable offline.
- Alternative/error: invalid reference is rejected; failed save does not erase prior notes.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Record follow-up
  @BDD-10-001-01
  Scenario: Primary outcome
    Given application or interview context exists
    When candidate records communication, note, action or feedback
    Then record is linked to context and retrievable offline
  @BDD-10-001-02
  Scenario: Reject missing follow-up context
    Given prior notes exist and the target application does not exist
    When the candidate attempts to save a note linked to a nonexistent application
    Then the invalid reference is rejected and prior notes remain unchanged
```

## BEH-10-002 — Calculate metrics

- Requirement: RF-10-002
- Rules: —
- Acceptance: AC-05
- Precondition: stored applications and interviews exist.
- Input and action: candidate selects reporting period.
- Outcome: counts and rates reflect stored records with date range and defined denominators.
- Alternative/error: zero denominator displays not applicable, not a fabricated percentage.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Calculate metrics
  @BDD-10-002-01
  Scenario: Primary outcome
    Given stored applications and interviews exist
    When candidate selects reporting period
    Then counts and rates reflect stored records with date range and defined denominators
  @BDD-10-002-02
  Scenario: Show undefined rate
    Given stored records exist outside the selected reporting period
    When the candidate selects a period containing zero applications
    Then the rate with zero denominator is shown as not applicable
```

[Español](../es/03-behavior/BSD-010-follow-up.md)

History: 0.1.0 — 2026-12-16, PR #4 merged; 0.2.0 — concrete scenarios, review pending.
