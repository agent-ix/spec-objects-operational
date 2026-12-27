---
id: RUN-DRAFT-001
title: "ExampleSystemRecoveryDraft"
type: runbook
object: runbook
plan_form: recovery_draft
version: "draft-1"
---
# [RUN-DRAFT-001] ExampleSystemRecoveryDraft

## Steps

1. Restore the system and check service health.

## Recovery Steps

| Order | System | Owner | Stand-in | Expected Minutes | Check |
|---|---|---|---|---:|---|
| 1 | ix://example-org/example-kb/AST-001 | ix://example-org/example-kb/PRN-001 | ix://example-org/example-kb/PRN-002 | 45 | Confirm the service health check passes. |

## Recovery Authorization

| Authorized By | Start Condition |
|---|---|
| ix://example-org/example-kb/PRN-001 | Start after the incident lead declares the service unavailable. |
