---
id: CUT-001
title: "LedgerCutover"
type: cutover
object: cutover
---
<!-- cutover authoring template (spec-objects-operational). Contract:
     - Each value is its own "##" section: one inline-code line, or one table.
     - All sections are required. Decision is go or no-go. Rollback Point
       names the point a rollback returns to.
     - Optional frontmatter relationships: follows names the cutover_plan that
       was carried out; references names the system that was switched.
     - Invariants: one "### <clauseId>" per clause, each with one ocl fence. -->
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

```ocl
context LedgerCutover
inv GoNamesARollbackPoint:
  self.go implies self.rollbackPointNamed
```
