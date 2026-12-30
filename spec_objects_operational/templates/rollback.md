---
id: RBK-001
title: "LedgerRollbackRehearsal"
type: rollback
object: rollback
---
<!-- rollback authoring template (spec-objects-operational). Contract:
     - Each value is its own "##" section: one inline-code line, or one table.
     - All sections are required. Mode is executed or rehearsal.
     - Optional frontmatter relationships: follows names the cutover_plan that
       was carried out or rehearsed; references names the cutover or the system.
     - Invariants: one "### <clauseId>" per clause, each with one ocl fence. -->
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

```ocl
context LedgerRollbackRehearsal
inv WritesAreAccountedFor:
  self.completed implies self.writesAccounted
```
