---
id: RUN-DRAFT-001
title: "ExampleSystemRecoveryDraft"
type: runbook
object: runbook
plan_form: recovery_draft
version: "draft-1"
---
<!-- Recovery draft. Supplied values are checked using the recovery-plan
     schemas. Missing plans_for, recovery_step_for, step_owned_by,
     step_stand_in_by and authorized_to_start links remain missing; a reader
     must not guess them. This form is not a complete recovery plan and is
     never counted as one. The `ix://` addresses are examples: write those of
     your own records, since validation refuses an address that names none. -->
# [RUN-DRAFT-001] ExampleSystemRecoveryDraft

## Steps

1. Restore the system and check service health.

## Recovery Steps

| Order | System | Owner | Stand-in | Expected Minutes | Check |
|---|---|---|---|---:|---|
| 1 | ix://example-org/example-kb/AST-001 | ix://example-org/example-kb/PRN-001 | ix://example-org/example-kb/PRN-001 | 45 | Confirm the service health check passes. |

## Recovery Authorization

| Authorized By | Start Condition |
|---|---|
| ix://example-org/example-kb/PRN-001 | Start after the incident lead declares the service unavailable. |
