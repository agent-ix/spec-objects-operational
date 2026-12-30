---
id: RET-001
title: "OldLedgerRetirement"
type: retirement
object: retirement
---
<!-- retirement authoring template (spec-objects-operational). Contract:
     - Each value is its own "##" section: one inline-code line, or one table.
     - All sections are required. Action is retained or destroyed, and each
       data row names its rule.
     - Optional frontmatter references name the record of the retired system.
     - Invariants: one "### <clauseId>" per clause, each with one ocl fence. -->
# [RET-001] OldLedgerRetirement

The old ledger service is switched off.

## Date

`2026-06-30`

## Approver

`Head of Finance Operations`

## Retired System

`Old ledger service`

## Readers

| Reader | Confirmed Gone |
|---|---|
| Monthly statement job | 2026-06-02 |
| Audit export | 2026-06-16 |

## Data Disposition

| Data | Action | Rule |
|---|---|---|
| Posted entries | retained | Accounting records, kept ten years |
| Test accounts | destroyed | Test data, destroyed at retirement |

## Access Removed

| Access | Removed On |
|---|---|
| Operator accounts | 2026-06-30 |
| Database service credential | 2026-06-30 |

## Invariants

### NoReaderRemains

```ocl
context OldLedgerRetirement
inv NoReaderRemains:
  self.retired implies self.readersGone
```
