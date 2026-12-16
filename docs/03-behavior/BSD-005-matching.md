# BSD-005 — Job matching

Version: 0.1.0 | Status: Draft — review required

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-05-001 — Explain fit

- Requirement: RF-05-001
- Rules: —
- Acceptance: AC-04
- Precondition: profile and canonical vacancy exist.
- Input and action: candidate requests fit assessment.
- Outcome: assessment identifies supporting facts, mandatory gaps and unknowns for user review.
- Alternative/error: missing evidence is unknown, not proof of mismatch; no automatic rejection.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Explain fit
  @BDD-05-001-01
  Scenario: Primary outcome
    Given profile and canonical vacancy exist
    When candidate requests fit assessment
    Then assessment identifies supporting facts, mandatory gaps and unknowns for user review
  @BDD-05-001-02
  Scenario: Alternative or failure
    Given profile and canonical vacancy exist
    When the vacancy requires a certification not documented in the profile
    Then the assessment marks the certification evidence as unknown and does not reject the candidate automatically
```

[Español](../es/03-behavior/BSD-005-matching.md)
