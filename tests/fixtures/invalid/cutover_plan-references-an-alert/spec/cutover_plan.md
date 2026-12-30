---
id: CPL-001
title: "LedgerCutoverPlan"
type: cutover_plan
object: cutover_plan
relationships:
  - target: "ALR-001"
    type: "references"
---
# [CPL-001] LedgerCutoverPlan

The planned switch of account postings to the new ledger, and the way back.

## Planned Date

`2026-03-21`

## State Before

`Postings are written to the old ledger and copied to the new one`

## State After

`Postings are written to the new ledger only`

## Switch Steps

| Order | Step |
|---|---|
| 1 | Stop postings to the old ledger |
| 2 | Compare the balances of both ledgers |
| 3 | Open postings on the new ledger |

## Return Point

`Old ledger snapshot taken when postings stop`

## Way Back Steps

| Order | Step |
|---|---|
| 1 | Stop postings to the new ledger |
| 2 | Replay the new postings into the old ledger |
| 3 | Open postings on the old ledger |

## Point Of No Return

`The first month-end close on the new ledger`

## New System Writes

`Exported from the new ledger and replayed into the old one in posting order`

## Invariants

### WayBackEndsAtMonthClose

```filament
self.monthClosed implies not self.wayBackOpen
```
