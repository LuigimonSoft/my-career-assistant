# BSD-007 — Applications

Version: 0.2.0 | Status: merged baseline revision — approval pending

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
  Scenario: Warn about duplicate application
    Given an application already exists for the vacancy and selected route
    When the candidate attempts to register a second application for the same vacancy and route
    Then a duplicate warning is shown and no second application is silently created
```

## BEH-07-002 — Configure stages and track stage history

- Requirement: RF-07-002
- Rules: BR-02
- Acceptance: AC-04
- Precondition: candidate can edit stage configuration; recording a transition requires an existing application.
- Input and action: candidate creates, renames or reorders stages, saves configuration and records a submission or transition to a valid stage.
- Outcome: saved configuration is retrievable after restart and stages are available for applications; timestamped history and exact submitted resume reference are retained.
- Alternative/error: configuration with an empty stage name or a transition with a nonexistent stage or resume reference is rejected without changing valid configuration or overwriting history.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Configure stages and track stage history
  @BDD-07-002-01
  Scenario: Record transition and preserve history
    Given an application and configured stages exist
    When the candidate records a submission with a valid resume version and a transition to a valid stage
    Then timestamped history and exact submitted resume reference are retained
  @BDD-07-002-02
  Scenario: Reject invalid transition
    Given an application with history and configured stages exist
    When the candidate requests a transition to a nonexistent stage
    Then the transition is rejected and history remains intact
  @BDD-07-002-03
  Scenario: Save custom stages
    Given the candidate can edit stage configuration
    When the candidate creates a stage named "Technical interview", renames it to "Technical assessment", reorders it and saves
    And restarts the application
    Then the stage "Technical assessment" appears in the saved order
    And is available for selection in an application
  @BDD-07-002-04
  Scenario: Reject invalid configuration
    Given a valid saved stage configuration exists
    When the candidate attempts to save a stage with an empty name
    Then the change is rejected and valid configuration remains intact
  @BDD-07-002-05
  Scenario: Reject invalid resume reference
    Given an application with history exists
    When the candidate records a submission with a nonexistent resume reference
    Then the submission is rejected and history remains intact
```

[Español](../es/03-behavior/BSD-007-applications.md)

History: 0.1.0 — 2026-12-16, PR #4 merged; 0.2.0 — concrete scenarios, review pending.
