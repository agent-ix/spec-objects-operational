---
id: RUN-REC-001
title: "ExampleSystemRecoveryPlan"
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
  - {type: approved_by, target: "ix://example-org/example-kb/PRN-001"}
---
<!-- Recovery-plan form of runbook. Ordinary runbooks need none of these
     frontmatter fields or sections. Approval is current only when its
     Approved Version exactly matches `version`; an edit needs new approval. -->
# [RUN-REC-001] ExampleSystemRecoveryPlan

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

## Approval

| Approved By | Approved Version | Approved At |
|---|---|---|
| ix://example-org/example-kb/PRN-001 | 1.0 | 2026-12-26T12:00:00Z |
