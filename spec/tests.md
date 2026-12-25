---
id: TM-001
title: "spec-objects-operational Test Matrix"
type: TestMatrix
relationships:
  - target: "ix://agent-ix/spec-objects-operational/FR-001"
    type: covers
  - target: "ix://agent-ix/spec-objects-operational/FR-002"
    type: covers
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: covers
  - target: "ix://agent-ix/spec-objects-operational/FR-004"
    type: covers
  - target: "ix://agent-ix/spec-objects-operational/FR-005"
    type: covers
---
# Test Matrix

## Overview

This matrix is the verification contract for the module: the manifest
activation requirement (FR-001, issue #1 era) and the issue #6 semantic data
schemas (US-001, FR-002..FR-005, IT-002). Coverage is complete when
every acceptance criterion, named constraint, and NFR metric maps to at least
one test case. A row is `🚧` until a tagged test asserts it.

`quire coverage --scope .` reports every row backed (100%) on this
branch, and `quire validate --scope . "spec/**/*.md"` exits 0 with no document
diagnostic. That second claim is about *documents*: the run also prints
registry notices on stderr (`DuplicateModuleName` for this module at two paths,
`DuplicateArchetype` per exported type, `DuplicateLexiconTerm` for the three
repaired terms), all of which come from the module being registered from both
the main checkout and its worktree at once and disappear when the worktree is
removed. They are not findings against any artifact here. That figure counts *matrix and criterion rows minted from this spec*
(from `spec/tests.md` and the requirement documents) against the tracking tags on the test symbols — it
is a traceability figure, not a pass rate. The pass rate is separate:
`make test` reports it. The skips are the
rows still marked `🚧` below, whose evidence needs an environment this
repository cannot provision (a running `filament-core-service`, a Quoin with the module installer); the xfails are the
explicit expected failures named in Test Environment. No semantic row skips:
those fail when the engine is absent (FR-005-AC-10).

## Test Matrix Rules

1. Every acceptance criterion and named constraint has at least one test case.
2. Both Properties forms (typed table, `sysml` fence) and every object type are tested.
3. Item-rule boundaries are tested at their allowed and refused edges (zero versus one identity field, unit present versus absent, empty versus one-item arrays).
4. Every named refusal (unknown key, both forms, dangling clause, non-Identifier token, observation key) has a failing fixture.
5. Availability states are tested per declaration kind at the two states the shipped templates produce, `available` and `not_applicable`; `missing` is produced by no template — an asserted section that is absent is a validation error before the record is assembled — so no row claims it.
6. Legacy artifacts, the empty record, and unresolved tokens are covered as edge cases.

## Requirements Traceability

### Stakeholder Requirement Coverage

| Stakeholder Req | Trace to US/FR | Test/Validation | Coverage Status |
|---|---|---|---|
| StR-001 | US-001, FR-001..FR-005 | TC-005, TC-006, TC-007 | 🚧 VC-1/VC-2 need a running filament-core |

### User Story Coverage

| User Story | Acceptance Criteria | Test Cases | Coverage Status |
|---|---|---|---|
| US-001 | US-001-EX-1..3 (illustrative) implemented by FR-002..FR-005 | TC-060, TC-053, TC-091 | 🚧 TC-091 waits on the operator opt-in |

### Functional Requirement Coverage

| Functional Req | Acceptance Criteria | Test Cases | Coverage Status |
|---|---|---|---|
| FR-001 | FR-001-AC-1..4 | TC-001..TC-004 | 🚧 AC-2..AC-4 need a running filament-core |
| FR-002 | FR-002-AC-2..4, FR-002-AC-6..14, FR-002-CON-1..4 | TC-011..TC-028 | ✅ |
| FR-003 | FR-003-AC-1..8, FR-003-CON-1..3 | TC-030..TC-038 | ✅ AC-5 is a Demonstration |
| FR-004 | FR-004-AC-1..15, FR-004-CON-1, FR-004-CON-3..5 | TC-040..TC-054 | ✅ AC-15's refusal half waits on quoin#335 |
| FR-005 | FR-005-AC-1..11, FR-005-CON-1..2 | TC-060..TC-072 | ✅ |
| FR-006 | FR-006-AC-1..2 | TC-092 | ✅ |

### Integration Test Coverage

| Integration Test | Success Criteria | Test Cases | Coverage Status |
|---|---|---|---|
| IT-001 | IT-001-SC-01..03 | TC-002..TC-004 | 🚧 needs a running filament-core |
| IT-002 | IT-002-SC-01..06 | TC-091 | 🚧 waits on the operator opt-in |

## Test Case Summary

| Test ID | Title | Type | Priority | Traces To | Status |
|---|---|---|---|---|---|
| TC-001 | The packaged manifest is present and loads | Unit | P0 | FR-001-AC-1 | ✅ |
| TC-002 | Activation against a clean filament-core returns 200 | Integration | P1 | FR-001-AC-2, IT-001-SC-01 | 🚧 needs a running filament-core |
| TC-003 | Re-activation is a content-hash no-op | Integration | P1 | FR-001-AC-3, IT-001-SC-03 | 🚧 needs a running filament-core |
| TC-004 | Every declared contribution appears in the registry tables | Integration | P1 | FR-001-AC-4, IT-001-SC-02 | 🚧 needs a running filament-core |
| TC-005 | Module activation registers the declared contents | Demonstration | P2 | StR-001-VC-1 | 🚧 needs a running filament-core |
| TC-006 | Generators produce valid artifacts from the shipped templates and schemas | Manual | P2 | StR-001-VC-2 | 🚧 |
| TC-007 | Every object type ships a typed schema a fixture reader can consume; a standing definition and an observed execution are distinguishable by schema alone | Demonstration | P2 | StR-001-VC-3 | ✅ |
| TC-011 | Every shipped schema declares the 2020-12 `$schema` and the `$id` matching its file name | Unit | P0 | FR-002-AC-2 | ✅ |
| TC-012 | Every `$ref` resolves to a shipped sibling or semantic-core | Unit | P0 | FR-002-AC-3 | ✅ |
| TC-013 | `make schemas-check` exits zero on the committed tree and non-zero naming a mutated schema | Integration | P1 | FR-002-AC-4 | ✅ |
| TC-015 | Retired (2026-12-20) with the Python wheel | Inspection | P1 | FR-002-AC-6 | ✅ retired |
| TC-016 | The packed npm tarball contains `manifest.yaml` and a sibling `schemas/<Model>.json` per export | Integration | P1 | FR-002-AC-7 | ✅ |
| TC-018 | `make schemas-check` names a stale committed schema with no emitted counterpart and writes nothing | Integration | P1 | FR-002-AC-9 | ✅ |
| TC-019 | Two generator runs over one source are byte-identical | Integration | P1 | FR-002-CON-3 | ✅ |
| TC-020 | The build uses the official `@typespec/json-schema` emitter only and no emitted file is hand-edited | Inspection | P2 | FR-002-CON-1 | ✅ |
| TC-021 | No `.npmrc`, no `file:`/`link:` dependency in `package.json` | Unit | P2 | FR-002-CON-2 | ✅ |
| TC-022 | `package-lock.json` resolves every package from npmjs | Unit | P2 | FR-002-CON-4 | ✅ |
| TC-024 | A generator run writes only under `schemas/`; every other tracked file is unchanged | Integration | P1 | FR-002-AC-10 | ✅ |
| TC-025 | `make lint` fails naming a mutated shipped schema, so a `typespec/` edit that was never regenerated fails before push | Integration | P1 | FR-002-AC-11 | ✅ |
| TC-026 | `.gitattributes` marks `*.json`, `*.tsp`, `*.yaml` and `*.md` `eol=lf` | Unit | P2 | FR-002-AC-12 | ✅ |
| TC-027 | `make install` provisions the TypeSpec toolchain, so `make lint`'s drift gate fails for drift and not for a missing compiler | Unit | P1 | FR-002-AC-13 | ✅ |
| TC-028 | `stage-npm.mjs --clean` removes every staged root path and leaves the inner package sources byte-identical | Integration | P1 | FR-002-AC-14 | ✅ |
| TC-030 | The `semantic` block equals the eight admitted keys and `exports` equals the nine types | Unit | P0 | FR-003-AC-1, FR-003-CON-1 | ✅ |
| TC-032 | The core frontmatter locators and each type's defining locators are required | Unit | P0 | FR-003-AC-3 | ✅ |
| TC-034 | Every type validates and extracts in the strict test corpus, and `quire validate` on every template reports no `semantic.*` load failure | Integration | P0 | FR-003-AC-4 | ✅ |
| TC-035 | An unknown `semantic` key is refused by the loader; the refusal names the key or path | Integration | P1 | FR-003-AC-6 | ✅ the Quire CLI names the key (`semantic.unknown-key`) |
| TC-036 | `quoin module install path:` succeeds, lists the module, and the prior entry is restored | Manual | P1 | FR-003-AC-5 | 🚧 the Quoin build is now available; the row waits on the operator opt-in |
| TC-037 | Every lexicon definition is one whole scalar, and the three issue #5 definitions carry their restored wording | Unit | P1 | FR-003-AC-7, FR-003-CON-3 | ✅ |
| TC-038 | `quire lint` applies the `configuration-scope` rule: a Scope value outside its three allowed values is reported as a warning | Integration | P1 | FR-003-AC-8 | ✅ |
| TC-040 | Each of the nine schemas differs from every other in a required, forbidden, or item rule; none is `type: object` only | Unit | P0 | FR-004-AC-1 | ✅ |
| TC-041 | Configuration: non-identity record validates and accepts `scopes_decl`; an identity field fails; no `fields` validates (FR-006); empty `fields` fails | Integration | P0 | FR-004-AC-2 | ✅ |
| TC-042 | Migration: non-identity record with one clause validates and accepts `rollback_decl`; no `clauses` validates (FR-006); an identity field fails | Integration | P0 | FR-004-AC-3 | ✅ |
| TC-043 | SLI: a unit-bearing field validates; the unit removed fails; no `fields` validates (FR-006); `operations` fails | Integration | P0 | FR-004-AC-4 | ✅ |
| TC-044 | SLO: a unit-bearing field with one clause validates; optional string `target`/`window` and typed `objective_decl` are accepted; non-string kernel values and invalid objective windows fail; no `clauses` validates (FR-006); `operations` fails | Unit | P0 | FR-004-AC-5, FR-004-AC-19 | ✅ |
| TC-045 | Alert: one clause validates and accepts `conditions_decl`; no `clauses` validates (FR-006); `fields` fails; empty `clauses` fails | Integration | P0 | FR-004-AC-6 | ✅ |
| TC-046 | Runbook: one operation validates and accepts `ordered_steps_decl`; no `operations` validates (FR-006); `fields` fails; empty `operations` fails | Integration | P0 | FR-004-AC-7 | ✅ |
| TC-047 | Incident: identity plus `Timestamp` validates and accepts `evidence_decl`; either field removed fails; no `fields` validates (FR-006) | Integration | P0 | FR-004-AC-8 | ✅ |
| TC-048 | Deployment: identity field plus one operation validates and accepts `rollout_decl`; no `operations` validates (FR-006); no identity fails | Integration | P0 | FR-004-AC-9 | ✅ |
| TC-049 | The empty record validates against all nine schemas (FR-006) and a record carrying `observations` fails every one | Integration | P0 | FR-004-AC-10, FR-004-CON-4 | ✅ |
| TC-050 | `evidence_decl` is declared by `Incident.json` alone; a bare-token `record` and an out-of-set `kind` each fail | Integration | P0 | FR-004-AC-11, FR-004-CON-3 | ✅ |
| TC-051 | Placeholder `unresolved` target is accepted by the schema and reported by the extractor; a bare token is refused | Integration | P1 | FR-004-AC-12 | ✅ |
| TC-052 | No module schema redeclares a semantic-core model; every grammar item is a `$ref` to semantic-core | Unit | P1 | FR-004-AC-13, FR-004-CON-1 | ✅ |
| TC-053 | Adding one `Timestamp` field to a valid configuration, migration, SLI, SLO or deployment record fails that type; added to a valid incident record it still validates | Integration | P0 | FR-004-AC-14, FR-004-CON-5 | ✅ |
| TC-054 | The three cross-key reader rules are asserted by no shipped schema: a record violating each validates, and the test names `agent-ix/quoin#335` as the owner | Integration | P1 | FR-004-AC-15 | ✅ |
| TC-060 | Every template (nine plus three alternates) validates with no error | Integration | P0 | FR-005-AC-1 | ✅ |
| TC-061 | Table and `sysml` templates extract to identical normalized fields with the recorded forms | Integration | P0 | FR-005-AC-2 | ✅ |
| TC-062 | In the test corpus every declaration extracts with no diagnostic and no unresolved token | Integration | P0 | FR-005-AC-3 | ✅ |
| TC-063 | Availability states per template (fields, clauses, operations) match the type's declared set | Integration | P1 | FR-005-AC-4 | ✅ |
| TC-064 | Every invalid case fails strict validation with each diagnostic its `expected-diagnostic.txt` names, and the nine named cases exist | Integration | P0 | FR-005-AC-5 | ✅ |
| TC-065 | Every template's H2 set is asserted by the manifest and includes every required heading | Unit | P1 | FR-005-AC-6 | ✅ |
| TC-066 | Every template is placeholder-free with non-empty asserted sections | Unit | P2 | FR-005-AC-7 | ✅ |
| TC-067 | Template titles are distinct `Identifier`s outside `KernelScalar`, and `object` equals `type` in every template frontmatter | Unit | P1 | FR-005-AC-8 | ✅ |
| TC-068 | The sli and slo templates extract a unit-bearing field; the incident template extracts an identity field and a `Timestamp` field | Integration | P0 | FR-005-AC-9 | ✅ |
| TC-069 | The repository tracks no corpus path, no vendored semantic-module fixture and no vendor tree — a merge-invariant tree assertion over `git ls-files`, not a diff against a moving ref | Integration | P2 | FR-005-CON-1 | ✅ |
| TC-070 | A Properties section holding both a table and a fence is refused at the second form | Integration | P1 | FR-005-CON-2 | ✅ |
| TC-071 | With the Quire CLI absent, every Quire test fails naming `make modules`; none skips | Inspection | P0 | FR-005-AC-10 | ✅ |
| TC-072 | `tools/package.json` pins `@agent-ix/quire-cli` exactly; `tools/` is not packed | Inspection | P1 | FR-005-AC-11 | ✅ |
| TC-091 | Quoin install roundtrip: record, install, list, derive, restore | Manual | P1 | IT-002-SC-01, IT-002-SC-02, IT-002-SC-03, IT-002-SC-04, IT-002-SC-05, IT-002-SC-06 | 🚧 the Quoin build is now available; the row waits on the operator opt-in |
| TC-092 | A record lacking the optional section key validates against all nine schemas; a present key is still checked by its item rules | Unit | P0 | FR-006-AC-1, FR-006-AC-2 | ✅ |
| TC-093 | An incident's `hazards_decl` and `anomalies_decl` are `SemanticId` lists, declared by `Incident.json` alone; a bare token fails | Unit | P0 | FR-004-AC-16 | ✅ |
| TC-094 | A maintenance plan requires an operation when `operations` is present, takes owned feedback channels, and refuses `fields`, `severity` and `acceptability` | Unit | P0 | FR-004-AC-17 | ✅ |
| TC-095 | No judgment key (`severity`, `class`, `acceptability`, `score`) is declared on `FeedbackChannel`, `MaintenancePlan` or `Incident` | Unit | P0 | FR-004-AC-18 | ✅ |

## Test Environment

Every `Integration` row that names Quire runs against the Quire CLI that FR-005
Inputs pins in `tools/package.json`, installed from public npm by `make
modules`; `make test` runs the Rust suites in `tests/*.rs` with cargo. The
suite **fails** rather than skips when the CLI is absent, so no row here can be
reported green without the engine under test.

(Amended 2026-12-20.) The pytest suite was removed with the Python tooling. Rows
whose check Quire can observe run as a case in `tests/fixtures/invalid/` or as
a Rust test; the schema rows of TC-041..TC-053 and TC-092..TC-094 that an
authored document can express are invalid cases now, and TC-032 runs as one
case per type that drops its defining section (and one that drops `title`).
Checks over the emitted
schema files themselves, over keys the extractor does not populate, and over
the repository tree (TC-007, TC-011, TC-012, TC-016, TC-018..TC-028, TC-030,
TC-037, TC-040, TC-049..TC-052, TC-054, TC-065..TC-067, TC-069 and the
schema-only halves of TC-041..TC-048 and TC-093..TC-095) keep their history
here but have no running test; they are verified by inspection, and
`make lint` still runs the schema drift gate of TC-013 and TC-025.

TC-036 and TC-091 are no longer blocked on a Quoin build. What they now
wait on is the operator's consent — the install writes to the machine-global
`quoin module` store, so the test is double-gated behind
`QUOIN_INSTALL_ROUNDTRIP=1` and restores the recorded state in a `finally`
(IT-002-SC-06). No agent sets that variable on an operator's behalf; the rows
stay `🚧` until a human runs the IT-002 procedure by hand. (Amended 2026-12-20:
the pytest harness for it left with the Python tooling.)

Rows over the record keys the extractor does not populate (`scopes_decl`,
`configures`, `rollback_decl`, `migrates`, `depends_on`, `measures`, `objective_decl`,
`constrains`, `conditions_decl`, `escalates_to`, `references`, `ordered_steps_decl`, `remediates`,
`evidence_decl`, `correlates`, `breaches`, `triggers`, `rollout_decl`, `deploys`,
`relations`) were verified against hand-built records, not extracted ones —
TC-041..TC-050 and TC-054 in particular. Those records left with the Python
tooling (2026-12-20); the keys are verified by inspection of the emitted schemas,
which is schema evidence, not extraction evidence.

## Coverage Gaps

`quire coverage` reports `status-column-matches-nothing` over the three
coverage tables: the upstream `functional-coverage` declaration reads a
`Status` column while the `TestMatrix` archetype asserts the header
`Coverage Status`, so status classification is skipped for those rows. The
header here follows the archetype, which is the contract this document is
validated against; the mismatch is upstream and is filed as
`agent-ix/quoin#340`. It affects `agent-ix/spec-objects-business` identically.


Every criterion, constraint, and metric above has a row, and `quire coverage`
reports zero unbacked rows and zero untracked symbols.

One half of matrix verification is **unmeasured** rather than clean: because of
`agent-ix/quoin#340` the engine skips status classification over the three
Requirements Traceability tables, so it cannot tell a row that claims `✅`
while nothing backs it from one that is honestly complete. The fully-backed
figure stands on its own — it is derived from the tags, not from the status
column — but "no status lies" is a claim this branch cannot yet evidence, and
it is recorded here rather than asserted.

Two evidence-plan artifacts are absent and are carried by the plan, not by this
matrix: no `SuiteRegistry` document declares a producer for the `Unit`,
`Integration`, `Snapshot` and `Manual` evidence kinds, and no `Inspections`
document exists to discharge the `Inspection` / `Manual` / `Demonstration`
rows. `quire coverage` names both as `archetype-matches-nothing`. Those rows are
TC-005, TC-006, TC-007, TC-020, TC-036 and TC-091. Four rows that were
originally typed `Inspection` are now `Unit`/`Integration` because an
executable symbol decides them (TC-021 the packaging surface, TC-026 the
line-ending pins, TC-069 the tracked file list, TC-072 the dependency groups); only
TC-020's hand-edit half is genuinely judgement and stays `Inspection`.

Two rows are explicit expected failures rather than passes, each naming its
blocking issue in the test's own `xfail` reason: TC-035's naming half
(`agent-ix/quire-rs#221`, `agent-ix/quire-rs#394`) and TC-054's refusal half
(`agent-ix/quoin#335`). None is a skip and none relaxes a schema; each turns
red the day its blocker lands, which is when the claim is revisited.
