# BSD-003 — Job discovery

Version: 0.2.0 | Status: merged baseline revision — approval pending

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-03-001 — Discover or import

- Requirement: RF-03-001
- Rules: BR-09
- Acceptance: AC-02
- Precondition: authorized provider configured or manual source supplied.
- Input and action: candidate searches with criteria or imports manually.
- Outcome: normalized results are returned for identity processing.
- Alternative/error: unauthorized provider is not queried; manual import remains available.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Discover or import
  @BDD-03-001-01
  Scenario: Primary outcome
    Given authorized provider configured or manual source supplied
    When candidate searches with criteria or imports manually
    Then normalized results are returned for identity processing
  @BDD-03-001-02
  Scenario: Reject unauthorized provider access
    Given an unauthorized provider is listed and manual import is available
    When the candidate attempts a search through a provider without authorization
    Then no request is sent to that provider and manual import remains available
```

## BEH-03-002 — Preserve provenance

- Requirement: RF-03-002
- Rules: —
- Acceptance: AC-02
- Precondition: a source posting is received.
- Input and action: JDE normalizes posting.
- Outcome: source, URL, original facts, observation timestamp and external ID if available are preserved.
- Alternative/error: missing ID remains absent; malformed input is rejected with safe diagnostic.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Preserve provenance
  @BDD-03-002-01
  Scenario: Primary outcome
    Given a source posting is received
    When JDE normalizes posting
    Then source, URL, original facts, observation timestamp and external ID if available are preserved
  @BDD-03-002-02
  Scenario: Reject malformed source URL
    Given a source posting is received
    When JDE receives a posting with an invalid URL
    Then the malformed posting is rejected with a safe diagnostic
```

## BEH-03-003 — Handle partial failure

- Requirement: RF-03-003
- Rules: BR-09
- Acceptance: AC-02
- Precondition: one provider succeeds and another fails.
- Input and action: discovery run finishes or is retried.
- Outcome: successful results remain and provider-specific failure is reported; retry creates no duplicate observations.
- Alternative/error: cancellation stops new requests and preserves committed results.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Handle partial failure
  @BDD-03-003-01
  Scenario: Primary outcome
    Given one provider succeeds and another fails
    When discovery run finishes or is retried
    Then successful results remain and provider-specific failure is reported; retry creates no duplicate observations
  @BDD-03-003-02
  Scenario: Cancel discovery without losing results
    Given a discovery run has committed one result and another request is pending
    When the candidate cancels the run after one result is committed and before the next request
    Then no new request starts and the committed result remains available
```

[Español](../es/03-behavior/BSD-003-discovery.md)

History: 0.1.0 — 2026-12-16, PR #4 merged; 0.2.0 — concrete scenarios, review pending.
