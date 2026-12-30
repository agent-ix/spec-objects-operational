---
id: FR-019
title: "Say where a recovery plan and a backup key are kept"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/FR-011"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-operational/FR-013"
    type: depends_on
---
# FR-019: Say where a recovery plan and a backup key are kept

Tracked by Linear PLAT-3245.

## Description

A plan that is only on the system that it restores cannot be read when it is
needed. The same holds for the key of a backup. The module SHALL let a recovery
plan say where its copies are, and a backup name the system that holds its key,
so that a reader can check both before any drill.

## Behavior

- A `runbook` with a `plan_form` may have `## Plan Copies`, a table with `Copy`
  and `Kept At`. An ordinary runbook has none.
- `Kept At`, and `## Key Held At` of a backup, is one line. The `ix://` address
  of a governed asset says that the thing is on that system. Any other line is a
  place outside the systems.
- The section is optional, so a plan without it stays valid. A reader reports
  that the place was not checked. JSON Schema cannot compare records: Quoin
  FR-309 checks which systems are down when the plan is needed.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-019-AC-1 | The copies of a plan are extracted, a plan without them is accepted, and a row without a place, a table without the column and an ordinary runbook with copies are refused. | Test |
| FR-019-AC-2 | A backup whose key is held at the address of a system passes strict validation. | Test |

## Dependencies

- **Upstream**: FR-011 for backups and FR-013 for recovery plans.
- **Downstream**: Quoin FR-309.
