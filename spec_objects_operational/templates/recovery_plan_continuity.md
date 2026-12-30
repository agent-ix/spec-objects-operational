---
id: RUN-CONT-001
title: "ExampleSystemContinuityPlan"
type: runbook
object: runbook
plan_form: recovery_plan
version: "1.0"
relationships:
  - {type: plans_for, target: "ix://example-org/example-kb/RTG-001"}
  - {type: recovery_step_for, target: "ix://example-org/example-kb/AST-001"}
  - {type: step_owned_by, target: "ix://example-org/example-kb/PRN-001"}
  - {type: step_stand_in_by, target: "ix://example-org/example-kb/POS-001"}
  - {type: authorized_to_start, target: "ix://example-org/example-kb/PRN-001"}
  - {type: continues, target: "ix://example-org/example-kb/PROC-001"}
---
<!-- Recovery plan with its optional continuity parts (FR-017): how each
     critical process goes on by hand until its systems are back. Leave out
     every section that the plan doesn't need; workarounds and their steps go
     together. `Last Tried` is a date, or `never` with the result `not-tried`.
     `List Kept At` is the address of a system, or one line that says where the
     copy is. A list that is only on a system in this plan can't be read when
     it is needed. -->
# [RUN-CONT-001] ExampleSystemContinuityPlan

## Steps

1. Restore the system and confirm the service health check passes.

## Restore Order

| Order | System |
|---|---|
| 1 | ix://example-org/example-kb/AST-001 |

## Recovery Steps

| Order | System | Owner | Stand-in | Expected Minutes | Check |
|---|---|---|---|---:|---|
| 1 | ix://example-org/example-kb/AST-001 | ix://example-org/example-kb/PRN-001 | ix://example-org/example-kb/POS-001 | 45 | Confirm the service health check passes. |

## Plan Copies

| Copy | Kept At |
|---|---|
| Printed | The safe in the main office |
| File | ix://example-org/example-kb/AST-001 |

## Recovery Authorization

| Authorized By | Start Condition |
|---|---|
| ix://example-org/example-kb/PRN-001 | Start after the incident lead declares the service unavailable. |

## Manual Workarounds

| Process | Workaround | Lasts Minutes | Last Tried | Result |
|---|---|---:|---|---|
| ix://example-org/example-kb/PROC-001 | Take orders on paper forms | 480 | 2026-11-12 | passed |

## Workaround Steps

| Process | Order | Step | Role |
|---|---|---|---|
| ix://example-org/example-kb/PROC-001 | 1 | Hand out the numbered paper forms. | ix://example-org/example-kb/POS-001 |
| ix://example-org/example-kb/PROC-001 | 2 | Enter the forms once the system is back. | ix://example-org/example-kb/POS-001 |

## Work Sites

| Process | If Closed | Work From |
|---|---|---|
| ix://example-org/example-kb/PROC-001 | Main office | The warehouse office |

## Minimum Staff

| Process | Role | People |
|---|---|---:|
| ix://example-org/example-kb/PROC-001 | ix://example-org/example-kb/POS-001 | 2 |

## Contacts

| Process | Contact | Reason | List Kept At |
|---|---|---|---|
| ix://example-org/example-kb/PROC-001 | Order desk lead | Decides when paper forms start | Printed list in the warehouse office |
| ix://example-org/example-kb/PROC-001 | Carrier | Is told that labels are written by hand | ix://example-org/example-kb/AST-001 |
| ix://example-org/example-kb/PROC-001 | Carrier | Is told that labels are written by hand | Printed list in the warehouse office |
