---
id: FR-011
title: "Record recovery targets, backups and recovery drills"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-operational/FR-006"
    type: "depends_on"
---
# FR-011: Record recovery targets, backups and recovery drills

## Description

The operational module SHALL provide three object types for recovering a
system: `recovery_target`, `backup` and `recovery_drill`. A system, its
dependencies and its owner are a `governed_asset`; the plan and its steps are a
`runbook`. A value that a check compares is a frontmatter key. A duration is a
whole number of minutes or days. A link of the three types is a frontmatter
`relationships` entry, which is what Quire builds its edges from.

## Behavior

- A `recovery_target` states `max_downtime_minutes`,
  `max_data_loss_minutes` and `test_interval_days`, names one system with
  `target_for` and whoever set it with `set_by`.
- A `backup` states `interval_minutes`, `retention_days`, and where it is kept
  (`## Location`), the key it needs (`## Key`) and where that key is held
  (`## Key Held At`). It names one system with `backs_up`. Its last check is
  `checked_on` with `check_result` (`passed` or `failed`); the two are stated
  together or not at all.
- A `recovery_drill` states `record_source` (`exercise` or `imported`),
  `environment`, `started` and `ended` in UTC, `result` (`passed` or
  `failed`), `measured_downtime_minutes`, `measured_data_loss_minutes` and
  `validity_interval`, whose `end` is the date the next test is due. It names
  exactly one system (`drills`), runbook (`follows`), backup
  (`restores_from`) and target (`measured_against`), and whoever ran it
  (`performed_by`).
- A drill holds a `## Steps` table `Step | Result | Finished At`, with a result
  of `passed`, `failed` or `not-run`. A failed drill holds a
  `## Corrective Actions` table `Action | Reference`.
- A passed drill with a failed or unrun step is refused.
- A `runbook` may hold a `## Restore Order` table `Order | System`.
- The following are reported: a critical system with no owner, no backup, or no
  passed drill in effect; a passed drill whose measured downtime or data loss
  exceeds its target; a drill in effect for longer than its target's test
  interval; a restore order that restores a system before one it depends on; a
  cycle in system dependencies.
- One query from a system returns its target, its backup with the latest passed
  check, its runbook, its owner and its latest drill.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-011-AC-1 | A template and an example of each of the three types pass strict validation. | Test |
| FR-011-AC-2 | A recovery target, backup or drill lacking a required value or link, or with a second system, is refused. | Test |
| FR-011-AC-3 | A critical system with an owner, a backup and a passed drill in effect is not reported; removing each one in turn, or leaving only a failed, expired or other system's drill, is reported. | Test |
| FR-011-AC-4 | A passed drill with all steps passed and both measures within target is not reported; one failed step, one unrun step or one missed target is refused or reported. A measure equal to its target is within it. | Test |
| FR-011-AC-5 | A restore order that follows the dependencies is not reported; one that restores a system before its dependency, omits a dependency, or follows a dependency cycle is reported. | Test |
| FR-011-AC-6 | A drill whose validity ends later than `ended` plus the test interval is reported; one ending on that date is not. | Test |
| FR-011-AC-7 | One query from a system returns the five answers, and states which of them is missing. | Test |
