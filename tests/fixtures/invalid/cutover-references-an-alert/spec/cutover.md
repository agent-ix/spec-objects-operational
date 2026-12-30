---
id: CUT-001
title: "LedgerCutover"
type: cutover
object: cutover
relationships:
  - target: "ALR-001"
    type: "references"
---
# [CUT-001] LedgerCutover

The switch of account postings to the new ledger.

## Date

`2026-03-21`

## Approver

`Head of Finance Operations`

## State Before

`Postings are written to the old ledger and copied to the new one`

## State After

`Postings are written to the new ledger only`

## Decision

`go`

## Rollback Point

`Old ledger snapshot LGR-SNAP-0321, taken at 2026-03-21 01:00 UTC`

## Invariants

### GoNamesARollbackPoint

```filament
self.go implies self.rollbackPointNamed
```
