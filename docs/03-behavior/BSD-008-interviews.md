# BSD-008 — Interviews and calendar

Version: 0.1.0 | Status: Draft — review required

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-08-001 — Manage interview schedule

- Requirement: RF-08-001
- Rules: BR-07
- Acceptance: AC-05
- Precondition: application and stage exist.
- Input and action: candidate schedules, reschedules or cancels with type, participants and timezone.
- Outcome: current status and prior schedule history are retained with timezone context.
- Alternative/error: ambiguous local time requires disambiguation; invalid date or stage is rejected.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Manage interview schedule
  @BDD-08-001-01
  Scenario: Primary outcome
    Given application and stage exist
    When candidate schedules, reschedules or cancels with type, participants and timezone
    Then current status and prior schedule history are retained with timezone context
  @BDD-08-001-02
  Scenario: Alternative or failure
    Given application and stage exist
    When the described alternative or failure condition occurs
    Then ambiguous local time requires disambiguation; invalid date or stage is rejected
```

## BEH-08-002 — Deliver local reminder

- Requirement: RF-08-002
- Rules: —
- Acceptance: AC-05
- Precondition: scheduled interview has reminder and platform permission.
- Input and action: reminder becomes due while supported runtime is available.
- Outcome: local notification is attempted and detectable outcome recorded; history retained.
- Alternative/error: denied permission or detectable missed delivery is shown; closed-app delivery not guaranteed.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Deliver local reminder
  @BDD-08-002-01
  Scenario: Primary outcome
    Given scheduled interview has reminder and platform permission
    When reminder becomes due while supported runtime is available
    Then local notification is attempted and detectable outcome recorded; history retained
  @BDD-08-002-02
  Scenario: Alternative or failure
    Given scheduled interview has reminder and platform permission
    When the described alternative or failure condition occurs
    Then denied permission or detectable missed delivery is shown; closed-app delivery not guaranteed
```

[Español](../es/03-behavior/BSD-008-interviews.md)
