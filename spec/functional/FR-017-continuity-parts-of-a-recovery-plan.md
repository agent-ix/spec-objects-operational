---
id: FR-017
title: "Record how the work goes on until the systems are back"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/FR-013"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-operational/FR-011"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: depends_on
---
# FR-017: Record how the work goes on until the systems are back

Tracked by Linear PLAT-3282.

## Description

A recovery plan says how systems come back. The module SHALL let the same plan
say how each critical process goes on until then: the manual workaround, where
people work, the fewest people needed, and who to contact. All of it is
optional. A runbook, a recovery plan and a recovery draft without it stay valid
unchanged.

## Behavior

A `runbook` with a `plan_form` MAY carry these sections. A runbook without a
`plan_form` SHALL NOT.

| Section | Columns | Rule |
|---|---|---|
| `## Manual Workarounds` | Process, Workaround, Lasts Minutes, Last Tried, Result | `Lasts Minutes` is a whole number above zero. `Last Tried` is a date with `Result` `passed` or `failed`, or `never` with `Result` `not-tried`. |
| `## Workaround Steps` | Process, Order, Step, Role | What to do by hand and which role does it. Present if and only if `## Manual Workarounds` is. |
| `## Work Sites` | Process, If Closed, Work From | Where people work when a site is closed. |
| `## Minimum Staff` | Process, Role, People | The fewest people of each role; a whole number above zero. |
| `## Contacts` | Process, Contact, Reason, List Kept At | Who to contact and why. `List Kept At` is the address of a governed asset when the list is on a system, and otherwise one line that says where the copy is. |

`Process` and `Role` are `ix://` addresses.

- The relationship `continues` SHALL go from a runbook to each `process` of the
  business module that its tables speak about.
- A `process` states that it is critical in its own record. The business module
  reports a critical process that no complete recovery plan `continues`
  (`agent-ix/spec-objects-business` FR-024). This module loads without that one.

The module records what the plan states. It does not decide whether a workaround
is good enough, how long an outage may last, or whether a person is available.

JSON Schema cannot compare rows with links or with other records. A reader
checks that each process in a table has a `continues` link and the reverse, that
each role and system exists, and that each contact is on a list that can be
read while the systems that the plan restores are down.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-017-AC-1 | A recovery plan with all five sections passes strict validation, and each row is extracted with its typed fields. | Test |
| FR-017-AC-2 | The runbooks, plans and drafts that have none of the sections validate and extract as before. | Test |
| FR-017-AC-3 | A plan with any single one of `## Work Sites`, `## Minimum Staff` or `## Contacts` is accepted; workarounds without steps, and steps without workarounds, are refused. | Test |
| FR-017-AC-4 | A duration or number of people that is zero or no whole number, a date with `not-tried`, `never` with a result, an unknown result, a process or role that is no address, and an empty cell are each refused. | Test |
| FR-017-AC-5 | A runbook with one of the sections and no `plan_form` is refused. | Test |
| FR-017-AC-6 | A `continues` link to a record that is no process is refused. | Test |

## Dependencies

- **Upstream**: FR-013 for the plan forms, FR-011 for governed systems, and the
  business module for `process`.
- **Downstream**: Quoin FR-308 answers what is needed to keep one process going.
