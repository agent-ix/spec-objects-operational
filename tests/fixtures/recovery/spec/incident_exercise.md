---
id: IEX-001
title: "ExampleSystemIncidentExercise"
type: incident_exercise
object: incident_exercise
record_source: exercise
started: 2026-12-03T09:00:00Z
ended: 2026-12-03T10:30:00Z
result: failed
scenario: "The example system stops at nine on a working day, and a customer reports it first"
relationships:
  - {type: exercises, target: "ix://example-org/example-kb/IRP-001"}
  - {type: took_part, target: "ix://example-org/example-kb/PRN-001"}
  - {type: took_part, target: "ix://example-org/example-kb/POS-001"}
---
# [IEX-001] ExampleSystemIncidentExercise

## Steps

| Step | Result | Finished At |
|---|---|---|
| Declare the incident | passed | 2026-12-03T09:12:00Z |
| Decide whether it has to be reported | passed | 2026-12-03T09:40:00Z |
| Tell the customers | failed | 2026-12-03T10:30:00Z |

## Corrective Actions

| Action | Reference |
|---|---|
| Print the list of customers and keep it in the office | TASK-31 |
