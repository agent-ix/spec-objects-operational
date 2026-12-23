---
id: SG-002
title: "LedgerCutoverStage"
type: stage_gate
object: stage_gate
---
# [SG-002] LedgerCutoverStage

The cut-over stage, not yet closed.

## Stage Status

`open`

## Entry Criteria

| Criterion | Met |
|---|---|
| The pilot stage is closed | yes |

## Exit Criteria

| Criterion | Met |
|---|---|
| All accounts are served by the new ledger | no |

## Invariants

### OpenStageIsUndecided

```filament
self.open implies self.undecided
```
