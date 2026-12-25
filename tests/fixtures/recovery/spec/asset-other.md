---
id: AST-002
title: "ReportService"
type: governed_asset
object: governed_asset
asset_kind: system
criticality: medium
---
# ReportService

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| name | String | 1..1 | |

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| source | depends_on | ix://example-org/example-kb/AST-001 | 0..* |
