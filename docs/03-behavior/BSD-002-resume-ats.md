# BSD-002 — Resume and ATS

Version: 0.1.0 | Status: Draft — review required

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-02-001 — Tailor resume

- Requirement: RF-02-001
- Rules: BR-01
- Acceptance: AC-01
- Precondition: confirmed profile facts and a vacancy exist.
- Input and action: candidate selects facts and reviews job-specific draft.
- Outcome: editable variant contains only confirmed facts and reviewed edits.
- Alternative/error: unsupported experience is flagged and cannot become a confirmed fact without user confirmation.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Tailor resume
  @BDD-02-001-01
  Scenario: Primary outcome
    Given confirmed profile facts and a vacancy exist
    When candidate selects facts and reviews job-specific draft
    Then editable variant contains only confirmed facts and reviewed edits
  @BDD-02-001-02
  Scenario: Alternative or failure
    Given confirmed profile facts and a vacancy exist
    When the described alternative or failure condition occurs
    Then unsupported experience is flagged and cannot become a confirmed fact without user confirmation
```

## BEH-02-002 — Version and export

- Requirement: RF-02-002
- Rules: BR-02
- Acceptance: AC-01
- Precondition: a reviewed resume exists.
- Input and action: candidate requests export in a supported format.
- Outcome: distinct version and exported artifact are associated; submitted version remains immutable.
- Alternative/error: failed export reports failure and does not mark an application submitted.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Version and export
  @BDD-02-002-01
  Scenario: Primary outcome
    Given a reviewed resume exists
    When candidate requests export in a supported format
    Then distinct version and exported artifact are associated; submitted version remains immutable
  @BDD-02-002-02
  Scenario: Alternative or failure
    Given a reviewed resume exists
    When the described alternative or failure condition occurs
    Then failed export reports failure and does not mark an application submitted
```

## BEH-02-003 — Explain ATS estimate

- Requirement: RF-02-003
- Rules: —
- Acceptance: AC-01
- Precondition: resume and vacancy requirements exist.
- Input and action: candidate requests analysis.
- Outcome: report explains estimated compatibility, missing keywords and formatting concerns without guarantee.
- Alternative/error: missing vacancy text is reported as insufficient evidence.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Explain ATS estimate
  @BDD-02-003-01
  Scenario: Primary outcome
    Given resume and vacancy requirements exist
    When candidate requests analysis
    Then report explains estimated compatibility, missing keywords and formatting concerns without guarantee
  @BDD-02-003-02
  Scenario: Alternative or failure
    Given resume and vacancy requirements exist
    When the described alternative or failure condition occurs
    Then missing vacancy text is reported as insufficient evidence
```

[Español](../es/03-behavior/BSD-002-resume-ats.md)
