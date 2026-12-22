---
id: INC-7
title: "Qualification network reportable incident"
type: incident
object: incident
reporting_clock_schema: quoin.reporting-clock/v1
---
# [INC-7] Qualification network reportable incident

An assessed incident generated an initial notice and two updates after new
information became available.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| incident_id | UUID | 1..1 | identity |
| detected_at | Timestamp | 1..1 | |

## Invariants

### DetectionTimeExists

```filament
present(self.detected_at)
```

## Timeline

- 2026-12-01T09:00Z — The utility determined that the incident was reportable.
- 2026-12-02T09:00Z — New information was confirmed.
- 2026-12-04T10:00Z — A second changed attribute was confirmed.

## Reporting clock

| Field | Value |
|---|---|
| Regime | cip008-reportable |
| Applicability decided by | Utility incident assessment lead |
| Aware at | 2026-12-01T08:40Z |
| Notification sent at | 2026-12-01T09:55Z |
| Fix available at | none |
| Handled at | none |
| Trust service | none |
| New information at | 2026-12-02T09:00Z, 2026-12-04T10:00Z |
| Determined at | 2026-12-01T09:00Z |

## Notices

| Recipient | Kind | Stage | Due | Sent | Reference |
|---|---|---|---|---|---|
| E-ISAC and CISA | authority | CIP-008 initial notification | 2026-12-01T10:00Z | 2026-12-01T09:55Z | report-001 |
| E-ISAC and CISA | authority | CIP-008 update | 2026-12-09T09:00Z | 2026-12-09T08:50Z | report-002 |
| E-ISAC and CISA | authority | CIP-008 update | 2026-12-11T10:00Z | 2026-12-11T09:45Z | report-003 |
