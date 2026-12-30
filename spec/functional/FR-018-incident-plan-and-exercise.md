---
id: FR-018
title: "Say beforehand who does what in an incident, and keep the exercises"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/FR-007"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-operational/FR-011"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-operational/FR-013"
    type: depends_on
---
# FR-018: Say beforehand who does what in an incident, and keep the exercises

Tracked by Linear PLAT-3281.

## Description

An incident record says what happened. The module SHALL also hold the plan made
before it, `incident_plan`: who may declare an incident, who decides, who tells
whom and who stands in. It SHALL hold each exercise that tried the plan,
`incident_exercise`.

## Behavior

| Record | Shape | Rule |
|---|---|---|
| `incident_plan` | `## Duties` with `Duty`, `Role`, `Stand-in`; optional `## Reporting Regimes` with `Regime`, `Applies Because` | At least one `responds_for` link to a governed asset and one `hands_over_to` link to a runbook. |
| `incident_exercise` | Frontmatter `record_source`, `started`, `ended`, `result` and `scenario`; `## Steps` and, when it failed, `## Corrective Actions`, with the columns of a recovery drill | Exactly one `exercises` link to a plan and at least one `took_part`. |

- A duty is `declare`, `decide`, `tell-customers`, `tell-authorities`,
  `tell-suppliers` or `tell-staff`. A role is the `ix://` address of who has it.
  A stand-in is such an address, or `none`.
- A regime is the key under which a clause pack holds its reporting rules, or
  `none`. The stages, recipients and deadlines SHALL come from that pack. The
  plan has no column for them.
- An exercise with a step that did not pass SHALL NOT have the result `passed`.
  One that ends before it starts is reported under `exercise-clock-order`.
- The module records who has a duty. It does not decide whether a rule applies,
  whether a person is available or whether a plan is good enough.

JSON Schema cannot compare records. A reader checks that each role exists and
has a holder, that a stand-in is someone else, and that a regime is known.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-018-AC-1 | A plan and an exercise pass strict validation, and each row is extracted with its fields. | Test |
| FR-018-AC-2 | A plan without a system or a recovery plan, an unknown duty, a role or stand-in that is no address, and a regime table with a deadline are refused. A stand-in of `none` and a plan without regimes are accepted. | Test |
| FR-018-AC-3 | A passed exercise with a step that failed, a failed one without a corrective action, one without a scenario or a participant, and one that ends before it starts are refused. | Test |

## Dependencies

- **Upstream**: FR-011 for governed systems, FR-013 for recovery plans, the
  governance module for people and roles, and the clause packs for the regimes.
- **Downstream**: Dossier FR-351 answers who decides, who tells whom and by when.
