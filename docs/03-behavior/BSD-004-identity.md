# BSD-004 — Job identity and source intelligence

Version: 0.1.0 | Status: Draft — review required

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
  Scenario: Alternative or failure
    Given two postings share corroborating employer and requisition evidence
    When the described alternative or failure condition occurs
    Then same title alone cannot cause automatic merge; conflicting evidence triggers distinct or review decision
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
  Scenario: Alternative or failure
    Given an ambiguous match or prior identity decision exists
    When the described alternative or failure condition occurs
    Then unresolved application mapping blocks correction; cancellation changes nothing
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
  Scenario: Alternative or failure
    Given direct publisher and agencies have source evidence
    When the described alternative or failure condition occurs
    Then earliest observation alone is insufficient; absent evidence yields unknown origin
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
  Scenario: Alternative or failure
    Given multiple routes have different compensation or terms
    When the described alternative or failure condition occurs
    Then no automatic route selection or fabricated compensation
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
  Scenario: Alternative or failure
    Given an observation has already been committed
    When the described alternative or failure condition occurs
    Then transaction failure leaves no partial identity or audit change
```

[Español](../es/03-behavior/BSD-004-identity.md)
