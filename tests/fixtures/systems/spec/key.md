---
id: KEY-001
title: "OrdersBackupKey"
type: encryption_key
object: encryption_key
algorithm: AES_256_GCM
---
# [KEY-001] OrdersBackupKey

Encrypts the backups of the order service.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| key_id | UUID | 1..1 | identity |
| locator | String | 1..1 | minLength: 1 |
