# BSD-006 — Companies and contacts

Version: 0.2.0 | Status: merged baseline revision — approval pending

Primary actor: candidate; external systems act through authorized adapters where applicable. Scenarios specified, not executed.

## BEH-06-001 — Manage relationships

- Requirement: RF-06-001
- Rules: —
- Acceptance: AC-04
- Precondition: candidate has organization or recruiter information.
- Input and action: candidate saves organization, contact and phone/email channels linked to vacancy or application.
- Outcome: records and context links are retrievable and editable.
- Alternative/error: invalid channel or nonexistent target is rejected without orphan relation.
- Numeric error: allocation pending technical catalog; do not expose internal details.

```gherkin
Feature: Manage relationships
  @BDD-06-001-01
  Scenario: Primary outcome
    Given candidate has organization or recruiter information
    When candidate saves organization, contact and phone/email channels linked to vacancy or application
    Then records and context links are retrievable and editable
  @BDD-06-001-02
  Scenario: Reject an orphan contact link
    Given a contact exists and the target application does not exist
    When the candidate links a contact to a nonexistent application
    Then the invalid link is rejected and no orphan relation is saved
```

[Español](../es/03-behavior/BSD-006-relationships.md)

History: 0.1.0 — 2026-12-16, PR #4 merged; 0.2.0 — concrete scenarios, review pending.
