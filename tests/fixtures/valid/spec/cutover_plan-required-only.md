---
id: CPL-002
title: "StatementCutoverPlan"
type: cutover_plan
object: cutover_plan
---
# [CPL-002] StatementCutoverPlan

The planned switch of monthly statements to the new ledger, and the way back.

## State Before

`Postings are written to the old ledger and copied to the new one`

## State After

`Postings are written to the new ledger only`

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
