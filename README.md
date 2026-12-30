# spec-objects-operational

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

> Filament Module: tier-2 operational ObjectTypes (configuration, migration, hook, job, sli, slo)

Agent-IX Filament module loaded by [`quire-cli`](https://github.com/agent-ix/quire-cli) and [`quoin`](https://github.com/agent-ix/quoin).

## Installing quire-cli

`@agent-ix` packages are published to public npm. Install the CLI globally:

```bash
npm install -g @agent-ix/quire-cli
```

See https://github.com/agent-ix/quire-cli#install for details.

## Install this module via npm

This module is also published as a config-only npm package: `@agent-ix/spec-objects-operational`.
The package root **is** the Filament module (`manifest.yaml` + schemas/templates),
so it works directly as a `--module` target or via quoin's `package:` source.

```bash
npm install @agent-ix/spec-objects-operational
```

```bash
# quoin — resolve the module from npm by name
quoin plugin install package:@agent-ix/spec-objects-operational

# or point any tool at the installed package root
quire validate spec/**/*.md --module node_modules/@agent-ix/spec-objects-operational
```

## Object types provided

| Object | `type:` | Description |
|--------|---------|-------------|
| Configuration | `configuration` | A service's tunable settings as a required `## Configuration` table (Name, Scope, Type, Default, Description), where Scope ∈ creation \| runtime \| session, plus optional load/reload Behavior. |
| Migration | `migration` | A database migration carrying its runnable, idempotent/guarded change in a required `## Migration` SQL code block. |
| SLI | `sli` | A service-level indicator defining what is measured (e.g. the success ratio) via a required `## Query` code block. |
| SLO | `slo` | A service-level objective with frontmatter `target` and `window` fields, describing the reliability goal and its error budget. |
| Alert | `alert` | A burn-rate/monitoring alert whose escalation logic is a required `## Flow` mermaid diagram; it names who gets it, and one that names nobody is reported. |
| Maintenance plan | `maintenance_plan` | How feedback on released software is received, documented and evaluated and how a modification is made, with a required `## Procedure` section; it records who is accountable and assigns no score or acceptability. |
| Runbook | `runbook` | An ordered, executable response procedure captured as a required `## Steps` list with the exact operator commands. |
| Incident | `incident` | A post-incident record with a required `## Timeline` of timestamped (UTC), ordered, factual events, and optional `## Notices` (who was told, when it was due and sent) and `## Recovery` (each step and its check) tables. |
| Deployment | `deployment` | A deployment topology rendered as a required `## Topology` mermaid diagram of replicas, services, and dependencies. |
| Stage gate | `stage_gate` | A stage of a move with its entry and exit criteria; a `closed` stage carries gate evidence, decision and approver; an optional `## Left In Place` table says what stays if the work stops there. |
| Cut-over plan | `cutover_plan` | A switch that is still ahead: the states before and after, the steps, the point to return to, the way back and the last moment it works. |
| Cut-over | `cutover` | A dated, approved go or no-go switch with the state before and after and the rollback point it names. |
| Rollback | `rollback` | A return to an earlier point, executed or rehearsed, with what happened to the new system's writes and the proof. |
| Retirement | `retirement` | A retired system with its departed readers, what was retained or destroyed under which rule, and the access removed. |
| Recovery target | `recovery_target` | How long one system may be down, how much data it may lose, how often that is tested, and who set it. |
| Backup | `backup` | The backup of one system or of one encryption key: where it is kept, the key it needs, where that key is held, and its last check. |
| Recovery drill | `recovery_drill` | One restore of one system: steps, measured downtime and data loss, result, and until when it holds. |
| Outage cost | `outage_cost` | Assessed impacts for a system at one hour, four hours, one day and one week, with optional financial amounts. |

An existing `runbook` can also be a versioned recovery plan. Its optional
recovery steps name a system, owner, stand-in, expected minutes and check; its
authorization states who may start it and under what condition. An optional
approval names its approver, timestamp and exact plan version. Readers treat an
approval as current only when its version equals the runbook's `version`; a
plan edit requires a new approval.

## Contract assets

- `typespec/main.tsp` is the only definition of the types: each declaration
  record and its support models, built on `@agent-ix/semantic-core` without
  redeclaring its grammar items.
- `spec_objects_operational/schemas/` holds the JSON Schemas the official
  `@typespec/json-schema` emitter writes from it through
  `scripts/generate-schemas.mjs` (`make schemas`). Never edit them by hand;
  `make schemas-check` fails when they drift from the source.
- `spec_objects_operational/manifest.yaml` is written by hand: the semantic
  block, eighteen exported object types, their allowed links, Markdown extraction
  and the `configuration-scope` lint rule.
- `spec_objects_operational/templates/` holds one starter artifact per object
  type, plus `sysml` fence alternates for configuration, SLI and deployment.

An incident, a retirement, a cut-over plan, a cut-over and a rollback can
reference the record of the system they are about: any record of another module
whose type carries the role `assessable`. A cut-over and a rollback name the plan
they carried out with `follows`.

An SLI, an SLO, a deployment and a configuration can name the system they are
for: a `governed_asset` of the governance module that runs. A repository or a
dataset does not run and is refused. An alert names who gets it with
`escalates_to` and the system it is about with `references`. A backup can name
the encryption key it needs with `unlocked_by` and the asset it is stored on with
`kept_at`.

The npm package ships only the manifest, schemas, templates, README and
LICENSE; `scripts/stage-npm.mjs` stages them at pack time.

## How this module is used

### With quoin (recommended)

```bash
quoin plugin install path:../spec-objects-operational
quoin catalog list
quoin write . --types configuration,slo
quoin review
```

See https://github.com/agent-ix/quoin.

### With quire-cli directly

```bash
quire schema configuration --module ./spec_objects_operational
quire validate spec/**/*.md --module ./spec_objects_operational
quire extract SLO-001.md --module ./spec_objects_operational
```

The recovery types link to records of the governance module. The module loads
without it; the recovery links and checks take effect when a release of
`@agent-ix/spec-objects-governance` after 0.4.0 is passed with another
`--module`, along with the modules it depends on. The first release after 0.4.0
declares the `lifecycle` by which a `proposed` or `planned` system owes no
recovery drill. With 0.4.0 the rest works, but it refuses `proposed`, and when no
system states a `lifecycle`, Quire warns that the exemption matches nothing,
which `--strict` fails.

Without the governance module, `quire validate --okf --strict` fails on warnings
that these checks match nothing and that an alert has no recipient. A repository
that keeps no recovery records and names no recipients turns those warnings off:

```bash
quire validate --okf --strict --repo <org/repo>=<dir> \
  --severity trace:undeclared-relation-vocabulary=off \
  --severity trace:alert-without-recipient=off \
  --module ./spec_objects_operational
```

The settings turn off those warnings for every loaded module. Quoin's default
module set has this module without the governance module, so the default set
needs the governance module before this module is released.

An alert made from the shipped template is reported for a dangling reference and
for having no recipient until a principal, position, team or organizational unit
that is a record of the governance module replaces its example recipient.

See https://github.com/agent-ix/quire-cli#usage-instructions.

## Development

The tooling is the official TypeSpec compiler for the types and Rust for the
tests. There is no Python.

`make modules` builds the Quire CLI from source at the `quire-cli` commit named
in the `Makefile`.

```bash
make install        # npm ci: TypeSpec compiler, JSON Schema emitter, semantic-core
make schemas        # emit spec_objects_operational/schemas/ from typespec/main.tsp
make modules        # build the pinned Quire CLI into target/quire-cli/
make test           # cargo test: Quire over tests/fixtures and the templates
make test-governance MODULES_DIR=<dir>   # recovery tests against the real governance module
make lint           # schemas-check, cargo fmt --check, clippy
```

`cargo test` runs three suites. `corpus` validates the synthetic operational
corpus in `tests/fixtures/valid/` with `quire validate --okf --strict` and
expects no findings; each case in `tests/fixtures/invalid/<case>/` replaces or
adds one file and must raise every diagnostic its `expected-diagnostic.txt`
names. `records` checks what `quire extract --semantic` reads from the valid
corpus (resolved types, availability per type, the table and `sysml` forms,
the measurement and occurrence rows, documents without the optional sections)
and that `quire lint` applies the `configuration-scope` rule. `templates`
validates each shipped template against this module. The corpus writes its
invariants as `filament` clauses, because strict validation refuses `ocl`
clauses Quire carries unchecked. The Cargo package is test-only: it is never
published and is not in the npm package.

To add a rule, add the record to `valid/` if it needs one, then one
`invalid/<case>/` holding only the changed file and the diagnostic it must
raise.
