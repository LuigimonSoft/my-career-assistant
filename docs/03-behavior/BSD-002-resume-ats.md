# BSD-002 — Resume and ATS

Version: 0.2.0 | Status: merged baseline revision — approval pending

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
  Scenario: Reject unconfirmed experience
    Given a candidate profile and vacancy exist
    When the candidate adds an unconfirmed claim of five years of Rust experience
    Then the claim is flagged and is not saved as a confirmed fact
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
  Scenario: Handle denied export permission
    Given a reviewed resume exists
    When the export destination denies write permission
    Then the export failure is reported and no application is marked submitted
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
  Scenario: Report insufficient ATS evidence
    Given a resume exists but the vacancy text is empty
    When the candidate requests analysis with empty vacancy text
    Then the report identifies insufficient evidence and does not invent compatibility
```

[Español](../es/03-behavior/BSD-002-resume-ats.md)

History: 0.1.0 — 2026-12-16, PR #4 merged; 0.2.0 — concrete scenarios, review pending.
