# BSD-009 — Interview preparation

Version: 0.2.0 | Status: merged baseline revision — approval pending

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-09-001 — Prepare interview materials

- Requirement: RF-09-001
- Rules: —
- Acceptance: AC-05
- Precondition: interview or vacancy exists.
- Input and action: candidate edits pitch, technical and behavioral questions, answers and notes.
- Outcome: materials are saved with context and remain editable offline.
- Alternative/error: missing context is rejected; local drafts survive remote failure.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Prepare interview materials
  @BDD-09-001-01
  Scenario: Primary outcome
    Given interview or vacancy exists
    When candidate edits pitch, technical and behavioral questions, answers and notes
    Then materials are saved with context and remain editable offline
  @BDD-09-001-02
  Scenario: Preserve local drafts with invalid context
    Given a local draft exists and the selected interview or vacancy does not exist
    When the candidate attempts to save preparation notes for a nonexistent interview or vacancy
    Then the invalid context is rejected and existing local drafts are preserved
```

## BEH-09-002 — Request optional AI help

- Requirement: RF-09-002
- Rules: BR-01, BR-10
- Acceptance: AC-06
- Precondition: candidate has reviewed the proposed minimum data payload.
- Input and action: candidate grants or denies consent and requests preparation.
- Outcome: with consent suggestions remain editable and require review; without consent manual preparation works and no candidate data is sent.
- Alternative/error: provider failure retains draft; unsupported claims are not accepted as confirmed facts.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Request optional AI help
  @BDD-09-002-01
  Scenario: Primary outcome
    Given candidate has reviewed the proposed minimum data payload
    When candidate grants or denies consent and requests preparation
    Then with consent suggestions remain editable and require review; without consent manual preparation works and no candidate data is sent
  @BDD-09-002-02
  Scenario: Preserve draft after AI timeout
    Given the candidate has a local draft and reviewed the proposed minimum payload
    When the AI provider times out after the candidate consents to the reviewed payload
    Then the local draft remains available and no unsupported claim is confirmed
```

[Español](../es/03-behavior/BSD-009-preparation.md)

History: 0.1.0 — 2026-12-16, PR #4 merged; 0.2.0 — concrete scenarios, review pending.
