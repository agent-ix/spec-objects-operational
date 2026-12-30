---
id: IRP-001
title: "ExampleSystemIncidentPlan"
type: incident_plan
object: incident_plan
version: "1.0"
relationships:
  - {type: responds_for, target: "ix://example-org/example-kb/AST-001"}
  - {type: hands_over_to, target: "ix://example-org/example-kb/RUN-REC-001"}
---
# [IRP-001] ExampleSystemIncidentPlan

What the people of the example system do in the first hours of an incident.

## Duties

| Duty | Role | Stand-in |
|---|---|---|
| declare | ix://example-org/example-kb/POS-001 | ix://example-org/example-kb/PRN-001 |
| decide | ix://example-org/example-kb/PRN-001 | ix://example-org/example-kb/POS-001 |
| tell-customers | ix://example-org/example-kb/POS-001 | ix://example-org/example-kb/PRN-001 |
| tell-authorities | ix://example-org/example-kb/PRN-001 | ix://example-org/example-kb/POS-001 |

## Reporting Regimes

| Regime | Applies Because |
|---|---|
| nis2-significant-incident | The example organization runs an essential service. |
