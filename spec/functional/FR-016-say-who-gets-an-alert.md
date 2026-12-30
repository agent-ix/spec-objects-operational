---
id: FR-016
title: "Say who gets an alert and what it is about"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: "extends"
  - target: "ix://agent-ix/spec-objects-operational/FR-011"
    type: "depends_on"
---
# FR-016: Say who gets an alert and what it is about

## Description

An `alert` names the incident it becomes and the runbook, SLO and SLI it goes
with. The module SHALL let it name who gets it and the system it is about, and
report an alert that nobody gets, because nobody acts on it.

## Inputs

- The `allowed_links` of `alert` in the module manifest.

## Outputs

- An `escalates_to` link to whoever gets the alert, and a `references` link to
  the `governed_asset` it is about.
- An `alert-without-recipient` finding.

## Behavior

- `escalates_to` of an `alert` SHALL accept a `principal`, a `position`, a `team`
  and an `organizational_unit` of the governance module, in addition to an
  `incident`. These are the types that a step of a recovery plan names
  ([FR-013](./FR-013-recovery-plans-and-outage-costs.md)).
- `references` of an `alert` SHALL accept a `governed_asset`, in addition to a
  `runbook`, an `slo` and an `sli`.
- If no `escalates_to` link of an alert names one of the four, then the module
  SHALL report the alert as `alert-without-recipient`. An `incident` is what the
  alert becomes and does not count as a recipient.
- The finding is a warning, so an alert written before the link existed stays
  valid. `quire validate --strict` fails on it, as on every warning;
  `--severity trace:alert-without-recipient=off` turns it off for a repository
  that names no recipients.
- Strict validation SHALL refuse either link to any other type.
- The module SHALL NOT decide whether the recipient is on duty or was reached.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-016-AC-1 | An alert that a principal, a position, a team or an organizational unit gets validates under strict Quire validation without a finding. | Test |
| FR-016-AC-2 | An alert with no `escalates_to` link, and one with a link to an incident only, are reported with a warning, and validate without `--strict`. | Test |
| FR-016-AC-3 | An alert whose `escalates_to` names a system or a runbook, or whose `references` names a person or a backup, is refused. | Test |
| FR-016-AC-4 | An alert that references a system, a runbook, an SLO and an SLI, and one that names an incident beside its recipient, validate without a finding. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) for the manifest contract; [FR-011](./FR-011-recovery-target-backup-and-drill.md) for the governance module and what holds without it.
- **Downstream**: none.
