---
id: FR-014
title: "Plan a cut-over and its way back"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-operational/FR-008"
    type: "extends"
---
# FR-014: Plan a cut-over and its way back

## Description

The operational module SHALL provide the object type `cutover_plan`, which
records a switch that is still ahead and the way back from it. A `cutover` and a
`rollback` record what was done or rehearsed, with a date and an approver
([FR-008](./FR-008-stage-cutover-rollback-retirement.md)); a plan is a type of
its own, so that no reader takes a planned return for one that happened.

## Inputs

- A Markdown artifact with `object: cutover_plan`.
- The `cutover_plan`, `cutover` and `rollback` entries of the module manifest and
  their schemas.

## Outputs

- The extracted record of the plan, and the `follows` link from the cut-over or
  rollback that carried it out.

## Behavior

- Each value is read by the `record-sections` mapping from the `##` section of
  the same name, as in FR-008.
- These sections are required:

| Section | Holds |
|---|---|
| `State Before` | The state that the switch starts from |
| `State After` | The state that the switch ends in |
| `Return Point` | The snapshot, version or state that the way back returns to |
| `Way Back Steps` | A table `Order \| Step` with at least one row |
| `Point Of No Return` | The last moment or event at which the way back still works |
| `New System Writes` | What will happen to the writes made on the new system |

- `Planned Date`, a `YYYY-MM-DD` date, `Switch Steps`, a table `Order | Step`,
  and `Invariants` are optional.
- `Order` is a whole number from 1; a row with a lower one is done first.
- The record of a plan SHALL hold no approver, decision, mode or proof. A section
  outside the ones above stays prose and is not read.
- A switch with no way back is not a `cutover_plan`: the return point and the way
  back steps are required, as the rollback point of a `cutover` is.
- A plan may `references` a `migration`, a `deployment`, a `stage_gate`, a
  `runbook` or the record it is about
  ([FR-009](./FR-009-name-the-record-a-record-is-about.md)).
- A `cutover` and a `rollback` may name the plan they carried out with
  `follows`. `follows` of these two types SHALL accept a `cutover_plan` only, and
  a reader finds the plan of a switch by that link.
- A plan that a gate approves names that `stage_gate`; a `stage_gate` does not
  name the plan.
- What a `cutover` and a `rollback` require SHALL stay as FR-008 states it, with
  or without a plan.
- The module SHALL NOT decide whether the steps are enough, whether a plan was
  followed to the letter, or whether the point of no return has passed.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-014-AC-1 | A plan with every section, and one with the required sections only, validate under strict Quire validation without an approver or a proof, and extract their values. | Test |
| FR-014-AC-2 | A plan without a state before or after, a return point, way back steps, a point of no return or an answer for the new system's writes is refused, naming the missing key. | Test |
| FR-014-AC-3 | A cut-over and a rollback that follow a plan validate; each of them that follows a runbook is refused. | Test |
| FR-014-AC-4 | A cut-over without a date or an approver, and a rollback without a date, an approver or proof, are refused. | Test |
| FR-014-AC-5 | A plan with a section named for an approver, a decision, a mode or a proof validates, and its record holds none of them. | Test |
| FR-014-AC-6 | A plan that references a migration, a deployment, a stage gate and a runbook validates. | Test |
| FR-014-AC-7 | A step whose order is not a whole number from 1 is refused. | Test |

## Dependencies

- **Upstream**: [FR-008](./FR-008-stage-cutover-rollback-retirement.md) for the records of what was done; [FR-006](./FR-006-optional-sections-optional-keys.md): a key is required only when its section is.
- **Downstream**: none.
