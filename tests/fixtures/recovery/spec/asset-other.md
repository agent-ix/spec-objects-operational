---
id: AST-002
title: "ReportService"
type: governed_asset
object: governed_asset
criticality: medium
---
# ReportService

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| reads orders | depends_on | ix://example-org/example-kb/AST-001 | 0..* |
