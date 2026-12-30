---
id: FR-008
title: "Record stage gates, cut-overs, rollbacks and retirements"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-operational/FR-006"
    type: "depends_on"
---
# FR-008: Record stage gates, cut-overs, rollbacks and retirements

## Description

The operational module SHALL provide four object types that record what was
done while moving from one system to another: `stage_gate`, `cutover`,
`rollback` and `retirement`. A `migration` declaration still holds no execution
state; these records do, and they name a migration or deployment only through
a relationship.

## Behavior

- Each value is read by the `record-sections` mapping from the `##` section of
  the same name. A single value is one inline-code line; a list is one table.
  The declaration record is validated against the type's schema, so a missing
  or unreadable value is refused.
- A date is `YYYY-MM-DD`.
- `record-sections` applies to every type of the module. No key of the nine
  declaration types SHALL be named for a section their artifacts author as
  prose: a key this mapping would otherwise read is named for its
  `allowed_links` verb or ends in `_decl`
  ([FR-004](./FR-004-role-schemas.md)). The kernel frontmatter keys `target`,
  `window` and `reporting_clock_schema` cannot be renamed, so a `## Target`,
  `## Window` or `## Reporting Clock Schema` section raises a warning.
- Each of the four types admits `clauses`, authored under `## Invariants` and
  required by none ([FR-005](./FR-005-executable-skeletons.md)).
- `stage_gate`: `Stage Status` (`open` or `closed`), `Entry Criteria` and
  `Exit Criteria` (`Criterion | Met`, `Met` being `yes` or `no`), and when
  recorded `Gate Evidence` (`Reference | Date`), `Decision` (`approved`,
  `rejected` or `deferred`) and `Approver`. A `closed` stage SHALL carry gate
  evidence, a decision and an approver.
- A `stage_gate` may also state what stays if the work stops after its stage, in
  the table `Left In Place` (`Part | Runs | Usable Alone | Unfinished`). `Runs`
  says whether the part runs, and `Usable Alone` whether it can be used without
  the stages that never came; each is `yes` or `no`. `Unfinished` says what of it
  is not finished, and is empty when nothing is.
- `cutover`: `Date`, `Approver`, `State Before`, `State After`, `Decision`
  (`go` or `no-go`) and `Rollback Point`, all required.
- `rollback`: `Mode` (`executed` or `rehearsal`), `Date`, `Approver`,
  `Return Point`, `New System Writes` (what happened to the writes made on the
  new system) and `Proof` (`Reference | Date`), all required.
- `retirement`: `Date`, `Approver`, `Retired System`, `Readers`
  (`Reader | Confirmed Gone`), `Data Disposition` (`Data | Action | Rule`,
  `Action` being `retained` or `destroyed`) and `Access Removed`
  (`Access | Removed On`), all required.
- Each list, when required, holds at least one row, and every column of a row
  is required, except `Unfinished`.
- Each type may `references` a `migration` or a `deployment`; a `cutover` may
  also reference a `rollback` or a `stage_gate`, and a `rollback` a `cutover`.
  A `stage_gate` may also reference the `initiative` whose stage it closes, a
  type of the enterprise module. The module loads without that module.
- A `cutover`, a `rollback` and a `retirement` may also reference the record they
  are about ([FR-009](./FR-009-name-the-record-a-record-is-about.md)), and a
  `cutover` and a `rollback` may name the plan they followed
  ([FR-014](./FR-014-plan-a-cutover-and-its-way-back.md)).
- The module SHALL NOT decide whether a criterion should have been met, whether
  an approver had authority, or whether the evidence is sufficient.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-008-AC-1 | The accepted record of each of the four types validates under strict Quire validation and extracts its values. | Test |
| FR-008-AC-2 | A `closed` stage gate without gate evidence, decision or approver is refused, naming the missing key; an `open` one without them validates. | Test |
| FR-008-AC-3 | A cut-over without a rollback point is refused. | Test |
| FR-008-AC-4 | A rollback without proof, or with a mode outside its vocabulary, is refused; a rehearsal validates. | Test |
| FR-008-AC-5 | A retirement without access removed, or with a data row naming no rule, is refused. | Test |
| FR-008-AC-6 | A document of each of the nine declaration types carrying a section such as `## Rollback`, `## Rollout`, `## Evidence` or `## Depends On` validates under strict Quire validation. | Test |
| FR-008-AC-7 | A stage gate that references an initiative validates; one that references a type outside its list is refused. | Test |
| FR-008-AC-8 | A stage gate with a `Left In Place` table extracts each part with whether it runs, whether it is usable alone and what is unfinished; a part without a name or with an answer other than `yes` or `no` is refused; a stage gate without the section validates. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) for the manifest contract; [FR-006](./FR-006-optional-sections-optional-keys.md): a key is required only when its section is.
- **Downstream**: [FR-009](./FR-009-name-the-record-a-record-is-about.md) and [FR-014](./FR-014-plan-a-cutover-and-its-way-back.md).
