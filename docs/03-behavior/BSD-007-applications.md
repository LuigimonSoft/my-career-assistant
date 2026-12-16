# BSD-007 — Applications

Version: 0.1.0 | Status: Draft — review required

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-07-001 — Register application route

- Requirement: RF-07-001
- Rules: BR-06
- Acceptance: AC-04
- Precondition: canonical vacancy and selected route exist.
- Input and action: candidate records application.
- Outcome: application references vacancy and route; legitimate distinct routes may coexist.
- Alternative/error: same route duplicate is flagged and not silently created.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Register application route
  @BDD-07-001-01
  Scenario: Primary outcome
    Given canonical vacancy and selected route exist
    When candidate records application
    Then application references vacancy and route; legitimate distinct routes may coexist
  @BDD-07-001-02
  Scenario: Alternative or failure
    Given canonical vacancy and selected route exist
    When the described alternative or failure condition occurs
    Then same route duplicate is flagged and not silently created
```

## BEH-07-002 — Track stage history

- Requirement: RF-07-002
- Rules: BR-02
- Acceptance: AC-04
- Precondition: application and configured stages exist.
- Input and action: candidate records submission or stage transition.
- Outcome: timestamped history and exact submitted resume reference are retained.
- Alternative/error: invalid stage or resume reference is rejected; history is not overwritten.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Track stage history
  @BDD-07-002-01
  Scenario: Primary outcome
    Given application and configured stages exist
    When candidate records submission or stage transition
    Then timestamped history and exact submitted resume reference are retained
  @BDD-07-002-02
  Scenario: Alternative or failure
    Given application and configured stages exist
    When the described alternative or failure condition occurs
    Then invalid stage or resume reference is rejected; history is not overwritten
```

[Español](../es/03-behavior/BSD-007-applications.md)
