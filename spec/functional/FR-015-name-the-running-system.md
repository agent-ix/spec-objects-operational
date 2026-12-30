---
id: FR-015
title: "Name the running system that a target, deployment or setting is for"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: "extends"
  - target: "ix://agent-ix/spec-objects-operational/FR-011"
    type: "depends_on"
---
# FR-015: Name the running system that a target, deployment or setting is for

## Description

A backup and a recovery target name the system they are for, a `governed_asset`
of the governance module ([FR-011](./FR-011-recovery-target-backup-and-drill.md)).
The module SHALL let an `sli`, an `slo`, a `deployment` and a `configuration`
name the same record, so that one query from a system returns how well it has to
run, how it is deployed, how it is set, what holds its backup and how fast it has
to come back. Only an asset that runs can be measured, deployed or set.

## Inputs

- The `allowed_links` of `sli`, `slo`, `deployment` and `configuration` in the
  module manifest.
- The `asset_kind` that a `governed_asset` states in its frontmatter.

## Outputs

- A `measures`, `constrains`, `deploys` or `configures` link to a
  `governed_asset`.
- An `asset-does-not-run` finding.

## Behavior

- `measures` of an `sli`, `constrains` of an `slo`, `deploys` of a `deployment`
  and `configures` of a `configuration` SHALL accept a `governed_asset`, in
  addition to the types that carry the role each of them names.
- An asset runs when its `asset_kind` is `system`, `service`, `hardware`,
  `endpoint`, `environment` or `supplier-service`. A `repository` and a `dataset`
  do not run.
- If one of the four records names a governed asset that does not run, then the
  module SHALL report the record as an error, once for each such asset, naming the
  asset and its kind. An asset with a kind outside the vocabulary does not run. An
  asset that runs, named beside it, does not hide it.
- A link to a type that carries the role, such as an API endpoint, a queue or a
  port, SHALL NOT be reported by the check.
- The links are optional. A record with none is not reported.
- The module loads without the governance module. The check then matches nothing,
  as those of FR-011 do.
- The check needs an engine whose required relations have `every`; an engine
  without it refuses the manifest.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-015-AC-1 | An SLI, an SLO, a deployment and a configuration that name an asset of each kind that runs validate under strict Quire validation. | Test |
| FR-015-AC-2 | Each of the four that names only a repository, a dataset or an asset of an unknown kind is refused, with and without `--strict`. | Test |
| FR-015-AC-3 | Each of the four that names an endpoint declaration of another module validates, alone and beside a system; one that names a repository beside the endpoint is refused. | Test |
| FR-015-AC-4 | One path query from a system returns its SLI, SLO, deployment, configuration, backup and recovery target. | Test |
| FR-015-AC-5 | Each of the four that names a system and a dataset is refused with one finding, on the record, that names the dataset and its kind and not the system. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md) for the manifest contract; [FR-011](./FR-011-recovery-target-backup-and-drill.md) for the governance module and what holds without it.
- **Downstream**: none.
