---
id: SG-001
title: "LedgerPilotStage"
type: stage_gate
object: stage_gate
---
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

## Left In Place

| Part | Runs | Usable Alone | Unfinished |
|---|---|---|---|
| New ledger for the pilot accounts | partly | yes | |
| Nightly copy back to the old ledger | yes | no | Copies balances only, no postings |

## Invariants

### ClosedStageWasDecided

```filament
self.closed implies self.decided
```
