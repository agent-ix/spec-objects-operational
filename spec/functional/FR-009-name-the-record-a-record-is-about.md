---
id: FR-009
title: "Name the record that a record is about"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: "extends"
---
# FR-009: Name the record that a record is about

## Description

An `incident` says in words which system failed, and a `retirement` which one
was switched off. The module SHALL let these records, and the records of a
switch and a return, name the record of that system or of a part of it in
another module, so that a reader can go from the system to what happened to it.

## Inputs

- The `roles` section and the `allowed_links` of `incident`, `retirement`,
  `cutover_plan`, `cutover` and `rollback` in the module manifest.

## Outputs

- A `references` link from such a record to any record whose type carries the
  role `assessable`.

## Behavior

- The manifest SHALL declare the role `assessable`. It names no type of another
  module for this.
- `references` of `incident`, `retirement`, `cutover_plan`, `cutover` and
  `rollback` SHALL accept a type with the role, in addition to the targets they
  list.
- `cutover_plan` SHALL carry the role, so a risk or a control of another module
  can be about a plan. No other type of this module carries it.
- The link is optional. `Retired System` stays required, so a retirement can be
  read where the other module is not loaded.
- Strict validation SHALL refuse a link to a record whose type is neither listed
  nor carries the role.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-009-AC-1 | An incident, a retirement, a cut-over plan, a cut-over and a rollback that reference a record whose type is not listed and does not carry `assessable` are refused. | Test |
| FR-009-AC-2 | The role is known when only this module is loaded. | Test |
| FR-009-AC-3 | An incident, a retirement, a cut-over plan, a cut-over and a rollback that reference a record of another module whose type carries the role validate. | Test |
| FR-009-AC-4 | A record of another module that references by the role can name a cut-over plan and cannot name a cut-over. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) for the manifest contract.
- **Downstream**: a module that puts the role on its types.
