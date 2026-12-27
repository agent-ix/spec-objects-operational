---
id: FR-013
title: "Record recovery plans and outage costs"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/FR-011"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: depends_on
---
# FR-013: Record recovery plans and outage costs

## Description

The module SHALL let a `runbook` carry an optional recovery plan while leaving
ordinary runbooks valid. A runbook explicitly marked `recovery_draft` validates
each supplied value while allowing its plan, step and actor links to be
missing. It remains a draft and SHALL NOT be accepted or counted as a recovery
plan. A runbook marked `recovery_plan` keeps the complete relationship gates.
The plan records ordered systems, accountable owners,
stand-ins, expected minutes and checks; who may start it and the start
condition; and, when approved, who approved the exact version and when.

The module SHALL provide `outage_cost`, an assessment of one governed system
at one hour, four hours, one day and one week. Each impact states its kind and
a description. A financial amount and currency are optional together. A
`recovery_target` may link to the assessment that supports it.

## Behavior

| Record | Shape | Cardinality and rule |
|---|---|---|
| Recovery plan | Existing `runbook` with `plan_form: recovery_plan` and optional `version`, `Recovery Steps`, `Recovery Authorization` and `Approval` | Requires `plans_for`, `recovery_step_for`, `step_owned_by`, `step_stand_in_by` and `authorized_to_start` links. Each step has system, owner, stand-in, expected minutes and a check. A present approval has approver, version and timestamp; a reader considers it current only if its version exactly equals the runbook version. An edit needs a new approval. |
| Recovery draft | Existing `runbook` with `plan_form: recovery_draft` | Supplied values use the same schemas as a complete plan. Missing plan, step or actor links remain missing; readers do not infer or guess them. A draft never satisfies a recovery-plan query or relationship gate. |
| Outage cost | `outage_cost` with an `Impacts` table | At least one row for each of `one_hour`, `four_hours`, `one_day` and `one_week`; amount and currency appear together. Exactly one assessed system and one assessor. |
| Recovery target support | Optional `supported_by` relationship | At most one outage-cost assessment supports a target. |

All named systems and actors are frontmatter relationships using the
governance module's `governed_asset`, `principal`, `position`, `team` and
`organizational_unit` types. The module records assessments and plan facts; it
does not decide whether an outage cost is acceptable or whether a person is
authorized in a real organization. JSON Schema cannot compare ids across
records: a reader checks that each recovery-step system, owner, stand-in,
authorized actor and approver agrees with the corresponding relationship, and
that a supporting outage-cost record assesses the same system as its recovery
target. `plans_for` may name multiple targets.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-013-AC-1 | The recovery-plan and outage-cost shapes are emitted as TypeSpec JSON Schemas and pass strict validation with synthetic fixtures. | Test |
| FR-013-AC-2 | The existing ordinary runbook fixture remains valid without recovery-plan fields. | Test |
| FR-013-AC-3 | Missing an outage horizon, duplicating an assessed-system or assessor relationship, or supplying only amount or currency is refused. | Test |
| FR-013-AC-4 | One query starting at a governed system returns its outage-cost assessment, recovery target, recovery plan, every step owner and the total expected recovery time. | Consumer integration evidence |
| FR-013-AC-5 | A consumer recovery plan uses the `runbook` recovery-plan template and has an approval tied to the exact version. | Consumer evidence |
| FR-013-AC-6 | A `recovery_draft` with valid supplied step and authorization values passes strict validation without plan, step or actor links; malformed supplied values and an approval on a draft are refused. A `recovery_plan` still needs every complete-form relationship. | Test |

## Dependencies

- **Upstream**: FR-011 for recovery targets and governed systems; the governance
  module for system and actor identities.
- **Downstream**: PLAT-3238 and PLAT-3278 consume the template and approval
  contract.
