# BSD-004 — Job identity and source intelligence

Version: 0.2.0 | Status: merged baseline revision — approval pending

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-04-001 — Resolve vacancy identity

- Requirement: RF-04-001
- Rules: BR-03
- Acceptance: AC-02
- Precondition: two postings share corroborating employer and requisition evidence.
- Input and action: JISI evaluates both.
- Outcome: one canonical vacancy links two separate postings.
- Alternative/error: same title alone cannot cause automatic merge; conflicting evidence triggers distinct or review decision.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Resolve vacancy identity
  @BDD-04-001-01
  Scenario: Primary outcome
    Given two postings share corroborating employer and requisition evidence
    When JISI evaluates both
    Then one canonical vacancy links two separate postings
  @BDD-04-001-02
  Scenario: Do not merge on title alone
    Given two postings have the same title but different requisition identifiers
    When JISI evaluates two postings with the same title but different employer requisition identifiers
    Then the postings are not automatically merged and a distinct or review decision is recorded
```

## BEH-04-002 — Review and correct identity

- Requirement: RF-04-002
- Rules: BR-04, BR-05
- Acceptance: AC-03
- Precondition: an ambiguous match or prior identity decision exists.
- Input and action: candidate reviews evidence and confirms merge or split.
- Outcome: correction is audited, prior decisions preserved and application references remain valid or explicitly reassigned.
- Alternative/error: unresolved application mapping blocks correction; cancellation changes nothing.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Review and correct identity
  @BDD-04-002-01
  Scenario: Primary outcome
    Given an ambiguous match or prior identity decision exists
    When candidate reviews evidence and confirms merge or split
    Then correction is audited, prior decisions preserved and application references remain valid or explicitly reassigned
  @BDD-04-002-02
  Scenario: Block a split with unresolved references
    Given a prior identity decision has a linked application
    When the candidate attempts a split without assigning an application to a resulting vacancy
    Then the split is blocked and existing application references remain unchanged
```

## BEH-04-003 — Infer original source

- Requirement: RF-04-003
- Rules: BR-04
- Acceptance: AC-03
- Precondition: direct publisher and agencies have source evidence.
- Input and action: candidate requests origin analysis.
- Outcome: likely origin is shown with evidence and uncertainty; employer, publisher and agencies have distinct roles.
- Alternative/error: earliest observation alone is insufficient; absent evidence yields unknown origin.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Infer original source
  @BDD-04-003-01
  Scenario: Primary outcome
    Given direct publisher and agencies have source evidence
    When candidate requests origin analysis
    Then likely origin is shown with evidence and uncertainty; employer, publisher and agencies have distinct roles
  @BDD-04-003-02
  Scenario: Report unknown origin
    Given only observation dates are available for two postings
    When the candidate requests origin analysis when only observation dates are available
    Then the origin is shown as unknown rather than inferred from the earliest date
```

## BEH-04-004 — Compare application routes

- Requirement: RF-04-004
- Rules: BR-04
- Acceptance: AC-03
- Precondition: multiple routes have different compensation or terms.
- Input and action: candidate opens route comparison.
- Outcome: known terms show currency, period and provenance; unknown or conflicting values remain explicit.
- Alternative/error: no automatic route selection or fabricated compensation.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Compare application routes
  @BDD-04-004-01
  Scenario: Primary outcome
    Given multiple routes have different compensation or terms
    When candidate opens route comparison
    Then known terms show currency, period and provenance; unknown or conflicting values remain explicit
  @BDD-04-004-02
  Scenario: Preserve unknown salary
    Given two routes exist and only one reports salary
    When the candidate compares a route with missing salary against a route with a stated salary
    Then the missing salary is shown as unknown and no route is selected automatically
```

## BEH-04-005 — Idempotent ingestion

- Requirement: RF-04-005
- Rules: BR-03
- Acceptance: AC-02
- Precondition: an observation has already been committed.
- Input and action: same observation is submitted again, including concurrent retries.
- Outcome: existing outcome is returned without duplicate observation; changed observation is retained separately.
- Alternative/error: transaction failure leaves no partial identity or audit change.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Idempotent ingestion
  @BDD-04-005-01
  Scenario: Primary outcome
    Given an observation has already been committed
    When same observation is submitted again, including concurrent retries
    Then existing outcome is returned without duplicate observation; changed observation is retained separately
  @BDD-04-005-02
  Scenario: Roll back identity changes
    Given a new observation is being persisted in an identity and audit transaction
    When a persistence failure is injected before the identity and audit transaction commits
    Then no partial identity or audit change is committed
```

[Español](../es/03-behavior/BSD-004-identity.md)

History: 0.1.0 — 2026-12-16, PR #4 merged; 0.2.0 — concrete scenarios, review pending.
