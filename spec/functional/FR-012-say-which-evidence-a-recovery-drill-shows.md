---
id: FR-012
title: "Say which evidence a recovery drill shows"
type: FR
relationships:
  - target: "ix://agent-ix/quire-rs/FR-106"
    type: references
  - target: "ix://agent-ix/spec-objects-operational/FR-011"
    type: references
---
# FR-012: Say which evidence a recovery drill shows

## Description

A clause can ask for a recovery drill and for the parts of its record that it
needs. The manifest SHALL declare the kind `recovery-drill` with its facts, and
say with `provides` where a `recovery_drill` record holds each fact.

## Inputs

- The `evidence_kinds` section and the `recovery_drill` entry of the module
  manifest.

## Outputs

- The kind and `provides`.

## Behavior

| Type | Kind | Fact | Place | Note |
|---|---|---|---|---|
| `recovery_drill` | `recovery-drill` | `plan` | The link `follows` | The runbook |
| `recovery_drill` | `recovery-drill` | `backup_check` | The link `restores_from` | The backup, whose check a consumer reads |
| `recovery_drill` | `recovery-drill` | `timed_restore` | The field `result`, when it is `passed` | A failed drill shows no restore |
| `recovery_drill` | `recovery-drill` | `lessons` | The field `corrective_actions` | Optional in a passed record |

- A record SHALL show a fact only when its place holds something.
- A record that shows the facts says nothing about who made it. Whether a drill
  record is signed by a trusted key is checked by the consumer, and whether the
  clause is met is a person's judgment.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-012-AC-1 | The manifest declares the kind `recovery-drill` with the four facts of the table. | Test |
| FR-012-AC-2 | The manifest declares the places of the table for `recovery_drill`, and each names a match key or an allowed link of the type. | Test |

## Dependencies

- **Upstream**: [FR-011](./FR-011-recovery-target-backup-and-drill.md) for the
  record, and quire-rs FR-106 for how `evidence_kinds` and `provides` are read.
- **Downstream**: the clause packs, which name the kind, and `quoin`, which
  checks the signature of a drill.
