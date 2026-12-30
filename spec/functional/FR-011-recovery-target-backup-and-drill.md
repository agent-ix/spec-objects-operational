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
  (`## Key Held At`). It names what it is a backup of with `backs_up`: one
  system, or one `encryption_key` of the security module. Its last check is
  `checked_on` with `check_result` (`passed` or `failed`); the two are stated
  together or not at all.
- A `backup` may name the `encryption_key` it needs with `unlocked_by`, beside
  the text of `## Key`, and the `governed_asset` it is stored on with `kept_at`,
  beside the text of `## Location`.
- The backup of a key SHALL NOT count as the backup of a system that uses the
  key: `critical-system-without-backup` asks for a `backs_up` link to the system.
- A `recovery_drill` states `record_source` (`exercise` or `imported`),
  `environment`, `started` and `ended` in UTC with seconds, `result` (`passed` or
  `failed`), `measured_downtime_minutes`, `measured_data_loss_minutes` and
  `validity_interval`, whose `start` is at or after `ended` (a date alone is its
  00:00 UTC) and whose `end` is the date the next test is due. It may state
  `restored_release_commit`, the full lowercase SHA-1 or SHA-256 commit id of
  the released software restored by the drill. Without that field, the drill
  does not identify a restored release. It names
  exactly one system (`drills`), runbook (`follows`), backup
  (`restores_from`) and target (`measured_against`), and whoever ran it
  (`performed_by`).
- A drill holds a `## Steps` table `Step | Result | Finished At`, with a result
  of `passed`, `failed` or `not-run`. A failed drill holds a
  `## Corrective Actions` table `Action | Reference`.
- A passed drill with a failed or unrun step is refused.
- A `runbook` may hold a `## Restore Order` table `Order | System`.
- A link of a `governed_asset`, such as `depends_on`, `runs_on` or
  `owned_by_unit`, is a row of its `## Relationships` table, which the
  governance module makes Quire read.
- A restore comes after what a system needs and what it runs on: the order and
  the cycle checks follow both `depends_on` and `runs_on`.

## Governance module

The module SHALL load without the governance module, which declares
`governed_asset`, `principal`, `organizational_unit` and `team`. It declares no
`depends_on` on it, so a corpus that uses only the other types validates without
an error. A link to an `encryption_key` is optional and takes effect when the
security module is loaded. The recovery links and checks take effect when the
first release of the npm package `@agent-ix/spec-objects-governance` after 0.4.0,
or a later one, is loaded with this module: it declares the `criticality` and the
`lifecycle` that the checks read, `proposed` included. With 0.4.0 the other checks
work. It refuses `proposed`, `planned` exempts a system that states it, and when
no system states a `lifecycle`, Quire warns that the exemption matches nothing,
which `--strict` fails. A release before 0.4.0 has no `criticality` and refuses
the `depends_on` and `runs_on` rows. Quire cannot state a version for a module
that may be absent, so this minimum is not enforced at load. Without governance,
bundle validation warns that the recovery checks match nothing and that no alert
names a recipient ([FR-016](./FR-016-say-who-gets-an-alert.md)), and `--strict`
fails on those warnings unless it is given
`--severity trace:undeclared-relation-vocabulary=off` and
`--severity trace:alert-without-recipient=off`. Quoin's default module
set has this module without governance, so the default set needs governance
before this module is released.

The manifest declares these checks. An amount equal to its limit is within it,
and a value or linked record that a check needs and cannot read is a finding,
never a pass.

| Check | Reported when | Severity |
|---|---|---|
| `critical-system-without-owner` | a `critical` system has no `owned_by_unit` unit or team | warning |
| `critical-system-without-backup` | a `critical` system has no backup | warning |
| `critical-system-without-passed-drill` | a `critical` system has no passed drill whose validity covers the evaluation date, unless its `lifecycle` is `proposed` or `planned` | warning |
| `backup-beside-its-key` | a backup is `kept_at` an asset at which a backup of the key it is `unlocked_by` is kept too | warning |
| `drill-over-target` | a passed drill's measured downtime or data loss exceeds its target's | error |
| `drill-valid-too-long` | `validity_interval.end` is later than `ended`, or than `validity_interval.start`, plus the target's `test_interval_days` | error |
| `drill-clock-order` | `started` is later than `ended`, or `ended` is later than `validity_interval.start` | error |
| `drill-of-another-system` | the drill's target or backup is not for the drilled system, or its runbook's restore order does not list it | error |
| `restore-order` | a restore order does not put a system after each one it depends on or runs on, omits one, or lists a system twice or an unknown one | error |
| `cyclic-depends_on`, `cyclic-runs_on` | the `depends_on` links, or the `runs_on` links, form a cycle | engine default |

A system that is `proposed` or `planned` is not there yet, so there is nothing to
restore; it still owes an owner and a backup. A system that states another
`lifecycle`, or none, owes all three.

`backup-beside-its-key` compares links. A backup that does not name the key or
the place, and a backup of the key that does not name the place, are not
reported, and the text of `## Location` is not compared. A backup of the key at
the same place is reported also when the key has another backup elsewhere.

A warning still fails `quire validate --strict`. The checks need an engine with
`field_limits`, `row_order`, `link_agreement` with `rule`, `to_require` and
`unless`; an engine without them refuses the declarations.

One query from a system returns its target, its backup with the latest passed
check, its runbook, its owner and its latest drill.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-011-AC-1 | A template and an example of each of the three types pass strict validation. | Test |
| FR-011-AC-2 | A recovery target, backup or drill lacking a required value or link, or with a second system, is refused. | Test |
| FR-011-AC-3 | A critical system with an owner, a backup and a passed drill in effect is not reported; removing each one in turn, or leaving only a failed, expired or other system's drill, is reported. | Test |
| FR-011-AC-4 | A passed drill with all steps passed and both measures within target is not reported; one failed step, one unrun step or one missed target is refused or reported, as is a failed or unrun step cut off from the `## Steps` table by a blank line. A measure equal to its target is within it. | Test |
| FR-011-AC-5 | A restore order that follows the dependencies is not reported; one that restores a system before one it depends on or runs on, omits one, or follows a `depends_on` or `runs_on` cycle is reported. | Test |
| FR-011-AC-6 | A drill whose validity ends later than `ended` plus the test interval is reported; one ending on that date is not. | Test |
| FR-011-AC-7 | One query from a system returns the five answers, and states which of them is missing. | Test |
| FR-011-AC-8 | A drill that ends after `validity_interval.start` is reported, so a drill that has not happened is not in effect. | Test |
| FR-011-AC-9 | The module loads without the governance module, and a corpus of the other types has no error. Under `--strict` its only findings are the checks matching nothing and the alerts without a recipient, and none with those warnings off. With a release of governance after 0.4.0 the example corpus passes strict validation and the recovery checks fire. | Test |
| FR-011-AC-10 | A drill may omit `restored_release_commit`; when supplied, its full lowercase SHA-1 or SHA-256 commit id is preserved in extraction, and blank, shortened or non-commit values are refused. | Test |
| FR-011-AC-11 | A backup of an `encryption_key` validates, as does a backup that names the key it needs and the asset it is stored on; one whose `unlocked_by` names a system or whose `kept_at` names a key is refused. | Test |
| FR-011-AC-12 | A critical system whose key has a backup and which has none itself is reported, and a drill of the system that restored from the backup of the key is reported. | Test |
| FR-011-AC-13 | A `proposed` or `planned` critical system without a drill is not reported, and is reported without an owner or a backup; a critical system with another `lifecycle`, or none, and no drill is reported. | Test |
| FR-011-AC-14 | A backup kept at the asset where the backup of its key is kept is reported, naming that backup and the asset; so is one whose key has a second backup elsewhere. One kept elsewhere, and one where either place or the key is not named, is not. | Test |
