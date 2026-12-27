---
id: FR-007
title: "Record an incident's notices and recovery steps"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-operational/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: "depends_on"
---
# FR-007: Record an incident's notices and recovery steps

## Description

The operational module SHALL accept and retain every notice and recovery step
recorded for an incident, including the authored values and their order, so
incident response and recovery reports can list them. An incident may omit
either section; when a section is present it SHALL contain a table with at
least one data row. Existing incidents without either section remain valid
([FR-006](./FR-006-optional-sections-optional-keys.md)).

An incident may also carry a versioned reporting-clock input. The module
records the values a person supplies so a reporting clock can derive deadlines
and compare filed notices without making the person's applicability decision.

## Behavior

- `## Notices`: one row per notice. Without a typed clock evidence marker,
  use either the legacy header
  `Recipient | Kind | Due | Sent | Reference` or the reporting-clock header
  `Recipient | Kind | Stage | Due | Sent | Reference`; at least one row when
  present. `Stage` is the exact obligation-stage value and may repeat when a
  stage is reported more than once. The module preserves every row in order.
  Kind is `regulator`, `authority`, `customer`, `supplier`, `internal` or
  `other`; the `incident-notice-kind` lint rule warns on any other value.
- An incident with typed clock evidence SHALL declare
  `clock_evidence_schema: clock-events/v1`. In this version the incident may
  have one `## Notices` section. Every table in it SHALL use the reporting-clock header followed in order
  by `Recipient identity`, `Confirmed by`, `Receipt received at`,
  `Receipt reference`, `Confirmed recipient identity`, `Receipt recipient identity`,
  `Receipt incident`, `Receipt stage`, `Receipt notice reference`,
  `Confirmation incident`, `Confirmation stage`, and
  `Confirmation notice reference`. A row with `Sent` set to `none` remains
  an unsent notice. The optional `## Clock events` and `## Clock facts`
  tables SHALL use `Fact | Event identity | Occurred at` and `Fact | Value`,
  respectively, and contain a data row when present. The module preserves
  these values and their order for the reporting-clock consumer, which
  checks event identities, dates and receipt provenance.
- The optional frontmatter value `reporting_clock_schema` SHALL be the exact
  string `reporting-clock/v1` when present. The optional `## Reporting
  clock` table uses the header `Field | Value` and records these case-sensitive
  fields: `Regime`, `Applicability decided by`, `Aware at`, `Notification sent
  at`, `Fix available at`, `Handled at`, `Trust service`, `New information
  at`, and `Determined at`. `Regime` records the person's applicability
  decision. `Determined at` records the time at which a person decided that
  the incident is reportable, where the period of a rule starts at that
  decision: the determination of a CIP-008 reportable incident or attempt,
  the classification of an ICT-related incident as major under Regulation
  (EU) 2022/2554, or the determination that a cyber-attack is reportable under
  Article 38(3) of Regulation (EU) 2024/1366. `Notification sent at` records the time at which the
  incident notification itself was sent, never the time of an early warning:
  the 72-hour notification of the NIS2 Directive or of the Cyber Resilience
  Act, or the initial notification of a regime that has no early warning. The
  row of that notice in `## Notices` is the evidence; the field repeats its
  `Sent` time. A consumer SHALL NOT start a period from the field alone. In a
  regime where a period counts from that notification, a consumer SHALL report
  a value that no sent notice of that stage has as a contradiction. `Aware at` holds the time, or the `ix://` identity of a saved
  record whose own time a person takes as the time of awareness; the consumer
  reads that record and SHALL refuse a changed or missing one by its identity.
  Other time values are UTC instants;
  `none` is permitted for an optional fact, and `New information at` may hold
  a comma-separated list of UTC instants. The module preserves every row in
  order, including repeated recognized fields. A consumer SHALL treat
  duplicate recognized fields as ambiguous and SHALL NOT choose the last row.
  Missing decision, decision maker or awareness values remain valid record
  input for the clock to report as unresolved.
- A reporting-clock version marker does not make `## Notices` required. Its
  absence means no notices have been filed. A legacy five-column table remains
  valid, although a consumer that matches by stage cannot associate its rows
  with reporting obligations.
- `## Recovery`: one row per step, header exactly
  `Step | Done At | Check | Result`, at least one row when present. Result is
  `passed`, `failed` or `pending`; the `incident-recovery-result` lint rule
  warns on any other value.
- `Reference` names where the notice lives (a ticket, a filing, a message).
  It is text, not a link the module resolves.
- An incident may reference a `vulnerability` as well as a deployment, hazard
  or SOUP record.
- The module SHALL NOT decide whether a notice was late, which notices a
  regulation requires, or whether recovery is complete. It records times; a
  report or a clock elsewhere judges them.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-007-AC-1 | An incident with both tables validates under strict Quire validation, and an incident with neither table also validates. | Test |
| FR-007-AC-2 | A Notices or Recovery table whose header differs from the stated columns is refused, naming the section. | Test |
| FR-007-AC-3 | A notice kind or recovery result outside its vocabulary raises its lint warning, and the shipped incident raises neither. | Test |
| FR-007-AC-4 | An incident referencing a vulnerability emits one `references` edge to that vulnerability. | Test |
| FR-007-AC-5 | Quire extraction retains every notice and recovery row in authored order for each supported Notices header. | Test |
| FR-007-AC-6 | A present Notices or Recovery section without a Markdown table is refused, including when it contains only prose or a fenced table example. | Test |
| FR-007-AC-7 | A strict-valid clock-v1 Incident carries the exact schema marker and Reporting clock fields, and Quire extraction preserves two same-recipient notice rows with distinct Stage values in authored order. Repeated Stage values remain separate rows. | Test |
| FR-007-AC-8 | Quire extraction preserves missing Reporting clock facts as absent, retains `none` and comma-separated UTC values unchanged, and retains duplicate recognized Field rows in authored order for the consumer to flag as ambiguous. | Test |
| FR-007-AC-9 | Quire extraction preserves an `ix://` identity in `Aware at` unchanged. | Test |
| FR-007-AC-10 | Strict validation accepts the complete `clock-events/v1` structure and extraction retains the version, event and fact rows, and sent and unsent notice evidence in order. | Test |
| FR-007-AC-11 | Strict validation refuses an absent or unknown version on typed clock evidence, a Notices table from a different version, and a present Clock events or Clock facts section without its declared table. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) for the manifest extraction contract; [FR-006](./FR-006-optional-sections-optional-keys.md) for optional sections
- **Downstream**: [PLAT-2424](https://linear.app/agent-ix/issue/PLAT-2424/read-the-reporting-clocks-case-from-the-incident-record) and [quoin#1321](https://github.com/agent-ix/quoin/pull/1321) consume the versioned reporting-clock values and exact Stage strings. Missing applicability or awareness must produce named unresolved results; absent Notices means no filings and does not suppress deadline calculation.
