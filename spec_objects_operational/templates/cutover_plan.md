---
id: CPL-001
title: "LedgerCutoverPlan"
type: cutover_plan
object: cutover_plan
---
<!-- cutover_plan authoring template (spec-objects-operational). Contract:
     - It plans a switch that is still ahead. The switch and the return, once
       done or rehearsed, are a cutover and a rollback that name this plan
       with a follows relationship.
     - Each value is its own "##" section: one inline-code line, or one table.
     - Planned Date and Switch Steps are optional; leave the section out when
       there is none. Every other section but Invariants is required.
     - Return Point names what the way back returns to. Point Of No Return is
       the last moment or event at which the way back still works.
     - New System Writes says what will happen to the writes made on the new
       system before the return.
     - Any other section, such as an approver or a proof, stays prose and is
       not read.
     - Optional frontmatter references name the system the plan is about, a
       migration, a deployment, a stage_gate or a runbook.
     - Order is a whole number from 1; a lower one is done first.
     - Invariants: one "### <clauseId>" per clause, each with one ocl fence. -->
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

```ocl
context LedgerCutoverPlan
inv WayBackEndsAtMonthClose:
  self.monthClosed implies not self.wayBackOpen
```
