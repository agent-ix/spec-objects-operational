---
id: FR-010
title: "Say which evidence an incident record shows"
type: FR
relationships:
  - target: "ix://agent-ix/quire-rs/FR-105"
    type: references
  - target: "ix://agent-ix/spec-artifacts-process/FR-029"
    type: references
---
# FR-010: Say which evidence an incident record shows

## Description

A clause can ask for a kind of evidence and for the facts that it must show, without
naming a record type. The manifest SHALL say with `provides` which kind the type shows and
where a record holds each fact.

## Inputs

- The `incident` entry of the module manifest.

## Outputs

- `provides` on that entry.

## Behavior

- The manifest SHALL declare exactly these places:

| Type | Kind | Fact | Place | Note |
|---|---|---|---|---|
| `incident` | `incident-report` | `what_happened` | The field `timeline` |  |
| `incident` | `incident-report` | `notice` | The field `notices` | Optional in the record |
| `incident` | `incident-report` | `recovery` | The field `recovery` | Optional in the record |

- A record SHALL show a fact only when its place holds something.
- `notice` shows that the record lists a notice. The table can also hold a notice that is not sent yet, so a person still reads the row.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-010-AC-1 | The manifest declares the kind, facts and places of the table, and no others. | Test |
| FR-010-AC-2 | Each field that a place names is a match key of the same type, and each link is one that the type allows. | Test |

## Dependencies

- **Upstream**: [FR-007](./FR-007-incident-notices-and-recovery.md), spec-artifacts-process FR-029 for the kinds, and quire-rs FR-105
  for how `provides` is read. An engine without FR-105 ignores `provides`.
- **Downstream**: the clause packs, which name the kinds.
