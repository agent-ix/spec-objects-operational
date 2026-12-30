---
id: SG-001
title: "LedgerPilotStage"
type: stage_gate
object: stage_gate
---
<!-- stage_gate authoring template (spec-objects-operational). Contract:
     - Each value is its own "##" section: one inline-code line, or one table.
     - Stage Status is open or closed. A closed stage carries Gate Evidence,
       Decision (approved, rejected, deferred) and Approver.
     - Entry Criteria and Exit Criteria are required; Met is yes or no.
     - Optional frontmatter references name the initiative, migration or
       deployment whose stage this is.
     - Invariants: one "### <clauseId>" per clause, each with one ocl fence. -->
# [SG-001] LedgerPilotStage

The pilot stage of the move from the old ledger service to the new one.

## Stage Status

`closed`

## Entry Criteria

| Criterion | Met |
|---|---|
| Pilot accounts are loaded on the new ledger | yes |

## Exit Criteria

| Criterion | Met |
|---|---|
| Ten business days reconcile with no difference | yes |

## Gate Evidence

| Reference | Date |
|---|---|
| Reconciliation report LGR-R10 | 2026-03-13 |

## Decision

`approved`

## Approver

`Head of Finance Operations`

## Invariants

### ClosedStageWasDecided

```ocl
context LedgerPilotStage
inv ClosedStageWasDecided:
  self.closed implies self.decided
```
