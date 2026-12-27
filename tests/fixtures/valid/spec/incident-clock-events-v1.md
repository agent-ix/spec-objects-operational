---
id: INC-8
title: "Operator incident with typed notice evidence"
type: incident
object: incident
reporting_clock_schema: reporting-clock/v1
clock_evidence_schema: clock-events/v1
---
# [INC-8] Operator incident with typed notice evidence

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| incident_id | UUID | 1..1 | identity |
| detected_at | Timestamp | 1..1 | |

## Timeline

- 2027-01-28T09:00:00Z — The control service detected the unexpected image.
- 2027-01-29T09:30:00Z — The operator sent the early warning.

## Reporting clock

| Field | Value |
|---|---|
| Regime | nis2-significant-incident |
| Applicability decided by | Operator |
| Aware at | 2027-01-28T10:00:00Z |

## Clock events

| Fact | Event identity | Occurred at |
|---|---|---|
| Detected at | INC-8:detected:2027-01-28T09:00:00Z | 2027-01-28T09:00:00Z |
| Notice sent: NIS2 early warning | INC-8:notice:warning-001:2027-01-29T09:30:00Z | 2027-01-29T09:30:00Z |

## Clock facts

| Fact | Value |
|---|---|
| Detected at | 2027-01-28T09:00:00Z |

## Notices

| Recipient | Kind | Stage | Due | Sent | Reference | Recipient identity | Confirmed by | Receipt received at | Receipt reference | Confirmed recipient identity | Receipt recipient identity | Receipt incident | Receipt stage | Receipt notice reference | Confirmation incident | Confirmation stage | Confirmation notice reference |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Stand-in	CSIRT | authority | NIS2 early warning | 2027-01-29T10:00:00Z | 2027-01-29T09:30:00Z | warning-001 | stand-in-csirt | Operator | 2027-01-29T09:40:00Z | receipt-001 | stand-in-csirt | stand-in-csirt | INC-8 | NIS2 early warning | warning-001 | INC-8 | NIS2 early warning | warning-001 |
| Operator customers | customer | NIS2 recipient notice | none | none | none | operator-customers | none | none | none | none | none | none | none | none | none | none | none |
