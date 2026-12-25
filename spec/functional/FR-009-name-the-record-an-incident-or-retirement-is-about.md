---
id: FR-009
title: "Name the record an incident or a retirement is about"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: "extends"
---
# FR-009: Name the record an incident or a retirement is about

## Description

An `incident` says in words which system failed, and a `retirement` which one
was switched off. The module SHALL let both name the record of that system, or
of a part of it, in another module, so that a reader can go from the system to
what happened to it.

## Behavior

- The manifest SHALL declare the role `assessable` and no type of this module
  SHALL carry it. The module names no type of another module for this.
- `references` of `incident` and of `retirement` SHALL accept a type with the
  role, in addition to the targets they have.
- The link is optional. `Retired System` stays required, so the record can be
  read where the other module is not loaded.
- Strict validation SHALL refuse a link to a record whose type is neither listed
  nor carries the role.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-009-AC-1 | An incident and a retirement that reference a record whose type is not listed and does not carry `assessable` are refused. | Test |
| FR-009-AC-2 | The role is known when only this module is loaded and no type carries it. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) for the manifest contract.
- **Downstream**: a module gives its types the role, and checks that an incident and a retirement that reference them validate.
