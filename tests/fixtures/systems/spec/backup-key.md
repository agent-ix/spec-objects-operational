---
id: BKP-002
title: "OrdersBackupKeyBackup"
type: backup
object: backup
interval_minutes: 43200
retention_days: 365
relationships:
  - {type: backs_up, target: "ix://example-org/example-kb/KEY-001"}
  - {type: kept_at, target: "ix://example-org/example-kb/AST-012"}
---
# [BKP-002] OrdersBackupKeyBackup

A copy of the key that opens the backups of the order service.

## Location

`Key safe, slot 4`

## Key

`Key safe unlock key`

## Key Held At

`Two key holders, one half each`
