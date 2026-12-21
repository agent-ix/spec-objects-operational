---
id: FR-007
title: "Record an incident's notices and recovery steps"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-operational/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: "depends_on"
---
# FR-007: Record an incident's notices and recovery steps

## Description

The operational module SHALL accept and retain every notice and recovery step
recorded for an incident, including the authored values and their order, so
incident response and recovery reports can list them. An incident may omit
either section; when a section is present it SHALL contain a table with at
least one data row. Existing incidents without either section remain valid
([FR-006](./FR-006-optional-sections-optional-keys.md)).

## Behavior

- `## Notices`: one row per notice, header exactly
  `Recipient | Kind | Due | Sent | Reference`, at least one row when present.
  Kind is `regulator`, `authority`, `customer`, `supplier`, `internal` or
  `other`; the `incident-notice-kind` lint rule warns on any other value.
- `## Recovery`: one row per step, header exactly
  `Step | Done At | Check | Result`, at least one row when present. Result is
  `passed`, `failed` or `pending`; the `incident-recovery-result` lint rule
  warns on any other value.
- `Reference` names where the notice lives (a ticket, a filing, a message).
  It is text, not a link the module resolves.
- An incident may reference a `vulnerability` as well as a deployment, hazard
  or SOUP record.
- The module SHALL NOT decide whether a notice was late, which notices a
  regulation requires, or whether recovery is complete. It records times; a
  report or a clock elsewhere judges them.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-007-AC-1 | An incident with both tables validates under strict Quire validation, and an incident with neither table also validates. | Test |
| FR-007-AC-2 | A Notices or Recovery table whose header differs from the stated columns is refused, naming the section. | Test |
| FR-007-AC-3 | A notice kind or recovery result outside its vocabulary raises its lint warning, and the shipped incident raises neither. | Test |
| FR-007-AC-4 | An incident referencing a vulnerability emits one `references` edge to that vulnerability. | Test |
| FR-007-AC-5 | Quire extraction retains every notice and recovery row in authored order. | Test |
| FR-007-AC-6 | A present Notices or Recovery section without a Markdown table is refused, including when it contains only prose or a fenced table example. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) for the manifest extraction contract; [FR-006](./FR-006-optional-sections-optional-keys.md) for optional sections
