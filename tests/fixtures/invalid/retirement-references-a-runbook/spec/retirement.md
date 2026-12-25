---
id: RET-001
title: "OldLedgerRetirement"
type: retirement
object: retirement
relationships:
  - target: "RUN-001"
    type: "references"
---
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

```filament
self.retired implies self.readersGone
```
