---
id: RBK-001
title: "LedgerRollbackRehearsal"
type: rollback
object: rollback
relationships:
  - target: "ALR-001"
    type: "references"
---
# [RBK-001] LedgerRollbackRehearsal

A rehearsal of the return to the old ledger.

## Mode

`rehearsal`

## Date

`2026-03-14`

## Approver

`Head of Finance Operations`

## Return Point

`Old ledger snapshot LGR-SNAP-0314`

## New System Writes

`Exported from the new ledger and replayed into the old one in posting order`

## Proof

| Reference | Date |
|---|---|
| Balance comparison LGR-C14 | 2026-03-14 |

## Invariants

### WritesAreAccountedFor

```filament
self.completed implies self.writesAccounted
```
