---
id: FR-005
title: "Make every template an executable typed fixture"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-operational/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-operational/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-operational/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-071"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-072"
    type: "depends_on"
---
# FR-005: Make every template an executable typed fixture

## Description

Every template under `spec_objects_operational/templates/` SHALL author its
declarations in the quoin FR-071/FR-072 Markdown forms (typed `## Properties`
table by default, `## Invariants` clause fences, `## Operations`
subsections) and validate through Quire against this module, accompanied by
negative fixtures that fail for a named reason, so that the templates are the
module's executable positive fixtures and the negatives pin what the schemas
refuse.

## Inputs

- The rewritten templates `templates/<type>.md` (one per object type) and the
  alternate-form templates `templates/configuration.sysml.md`,
  `templates/sli.sysml.md`, `templates/deployment.sysml.md`.
- The test corpus `tests/fixtures/valid/`, which carries the templates'
  declarations (with `filament` clauses) and the documents without each
  optional section, and the invalid cases `tests/fixtures/invalid/<case>/`,
  each holding the file it changes or adds and an `expected-diagnostic.txt`
  naming the diagnostics it must produce.
- The Quire CLI (`quire validate`, `quire extract --semantic`, `quire lint`),
  pinned in the `Makefile` (see Behavior).

## Outputs

- A validation result per template with no error and no `semantic.record-invalid`.
- A semantic record per template whose `fields`, `clauses`, and `operations`
  availability match the type's declared set.

## Behavior

- Each template whose type declares `fields` (`configuration`, `migration`, `sli`, `slo`, `incident`, `deployment`) SHALL author `## Properties` as one table with the header exactly `Field | Type | Multiplicity | Constraints`.
- The `alert`, `runbook` and `maintenance_plan` templates SHALL carry no `## Properties` section, because `Alert`, `Runbook` and `MaintenancePlan` forbid `fields`.
- The `sli` and `slo` templates SHALL each carry at least one `## Properties` row whose `Type` cell has a trailing bracketed unit (for example `Decimal(5,4) [1]` or `Duration [ms]`), so the extracted record carries the measured field `Sli`/`Slo` require.
- The `incident` template SHALL carry one `identity` row and one `Timestamp` row, so the extracted record carries the identity and occurrence fields `Incident` demands when `fields` is present.
- The `configuration` and `migration` templates SHALL carry no `identity` row, because `Configuration` and `Migration` admit zero identity fields.
- The `configuration`, `sli`, and `deployment` alternate templates SHALL author the same declarations as one ```` ```sysml ```` fence of `attribute <name> : <Type>[<mult>] { <constraints> }` and `ref item <name> : <Type>[<mult>]` lines.
- Each alternate template SHALL declare the same fields as its table template, under that template's frontmatter `id` and `title`; the module therefore ships two files under one id by intent, and the identity of their extracted `FieldDecl[]` is the obligation FR-005-AC-2 tests.
- The test corpus SHALL carry each alternate's declarations under an id and title of its own, because a bundle resolves a `Type` cell against declaration titles and would otherwise raise `semantic.ambiguous-type` on a title two files share.
- The test suite SHALL verify FR-005-AC-3 with `quire extract --semantic` over the test corpus, so every `Type` cell resolves against the bundle the corpus forms. (Amended 2026-12-20: before, through the wheel's `extract_semantic` with an index built from the template frontmatter.)
- Every template SHALL author `## Invariants` with one `### <clauseId>` per clause, each owning exactly one ```` ```ocl ```` fence, because every object-type model of [FR-004](./FR-004-role-schemas.md) admits `clauses`; none requires one ([FR-006](./FR-006-optional-sections-optional-keys.md)).
- Each template's frontmatter SHALL carry `object: <type name>` beside `type: <type name>`, because Quire runs the semantic layer (extraction and record validation) on the `object:` archetype of a document; a template without it validates its headings only.
- The manifest SHALL gain a `required: false` `section_body` locator for every `## Properties`, `## Invariants`, and `## Operations` section a template introduces, so the section is asserted by the manifest and remains optional for existing artifacts.
- Each template whose type declares `operations` (`runbook`, `deployment`, `maintenance_plan`) SHALL author `## Operations` with one `### <name>` per operation, an optional `| Param | Type | Multiplicity | Constraints |` table, a `Returns:` line where the operation returns a value, and optional `Pre:`/`Post:` lines that, when present, name clause ids declared in the same artifact.
- Every template `title` SHALL be an `Identifier` (`^[A-Za-z_][A-Za-z0-9_]*$`), distinct across all templates and outside the `KernelScalar` names, so a `Type` cell can name it.
- Every `Type` cell that names another template SHALL use that template's `title`, so that under a bundle index built from the templates every non-kernel token resolves to `ix://agent-ix/spec-objects-operational/type/<Title>` with no `semantic.unresolved-type` finding.
- Every template SHALL keep every H2 heading whose manifest locator is `required: true` for its type.
- No template SHALL carry an H2 heading the manifest does not assert.
- Each template SHALL keep its kernel section with the heading, table columns, and fence language the manifest asserts: `## Configuration` (`Name | Scope | Type | Default | Description`) and `## Behavior` for `configuration`, the `## Migration` `sql` fence, the `## Query` fence for `sli`, the frontmatter `target`/`window` pair for `slo`, the `## Flow` mermaid fence for `alert`, `## Steps` for `runbook`, `## Timeline` for `incident`, `## Procedure` for `maintenance_plan`, and the `## Topology` mermaid fence for `deployment`.
- Where a typed section and a kernel section describe the same declarations (the configuration `## Properties` table and its `## Configuration` table; the runbook `## Operations` and its `## Steps` prose; the deployment `## Operations` and its `## Topology` diagram), the typed section SHALL be the authority and the kernel section a derived, human-facing view; the `## Configuration` table stays the asserted form while `agent-ix/quoin#335` decides the `scopes_decl` mapping.
- Three further overlaps run the other way — the kernel form is required and the typed key is optional and unpopulated — and for each of them the kernel form SHALL remain the authority until `agent-ix/quoin#335` publishes the mapping that fills the typed key: the alert `## Flow` mermaid fence carries the burn-rate thresholds, windows and severities that `conditions_decl` will carry; the slo frontmatter `target`/`window` pair carries the promise that `objective_decl` will carry; the incident `## Timeline` carries the ordering that `evidence_decl` and the occurrence fields will carry.
- Where the kernel form is the authority, no test SHALL assert agreement between it and its typed key, because the typed key is absent from every extracted record today; agreement becomes assertable only when the mapping lands.
- Each invalid case SHALL fail `quire validate --okf --strict` over the valid corpus with a finding, on one of the case's files, that carries each line of its `expected-diagnostic.txt`, covering at least: a configuration with an identity row (`semantic.record-invalid`), a migration carrying an `applied_at` `Timestamp` row (`semantic.record-invalid`), an SLI whose only field carries no unit (`semantic.record-invalid`), an alert carrying a `## Properties` table (`semantic.record-invalid`), a runbook whose `## Operations` declares no operation (`semantic.record-invalid`), an incident with no `Timestamp` row (`semantic.record-invalid`), a `## Properties` section carrying both a table and a fence (`semantic.properties-both-forms`), an operation whose `Post:` names an undeclared clause (`semantic.dangling-clause-ref`), and a `Type` token that is not an `Identifier` (`semantic.invalid-type-token`); the last three re-check the engine's published diagnostics under this module's schemas rather than re-specify them.
- Because many cases expect the same `semantic.record-invalid` code, each such case SHALL additionally name a substring of the failing schema location, keyword, or offending declaration, so a case cannot pass on a refusal it did not intend.
- The module SHALL pin the Quire CLI as a `quire-cli` commit on main in the `Makefile`; `make modules` builds it, with that commit's lockfile, under `target/quire-cli/`. It is a test-only tool and is never packed.
- If the Quire CLI is absent, then every Quire test SHALL fail — not skip — with a message naming `make modules`, so that no matrix row can pass or be reported green without the engine under test.
- Only a criterion this specification names as blocked SHALL be exempt from the previous rule, as an explicit expected failure naming the blocking issue. Today no criterion is.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-005-CON-1 | The repository SHALL track no `corpus/` path, no `fixtures/semantic-module` path and no `/vendor/` path, so the templates and negatives live in this repository only. The constraint is verified as a tree assertion over `git ls-files`, never as a diff against a moving ref: a merged change's path set is a fixed historical fact, so an `origin/main...HEAD` range empties on merge and turns the gate red for a branch that no longer exists. (Amended 2026-12-20: verified by inspection of the tracked tree; the pytest tree assertion left with the Python tooling.) | Boundary | Inspection |
| FR-005-CON-2 | A template SHALL carry one Properties form; the alternate form is a separate file, never a second block in the same artifact. | Integrity | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-005-AC-1 | Every standalone template file (eighteen types, plus three alternates) passes `quire validate` against this module with no error finding. Recovery templates with cross-record links pass strict validation in the complete synthetic recovery corpus. | Test |
| FR-005-AC-2 | For `configuration`, `sli`, and `deployment`, the table and `sysml` templates extract to identical normalized `fields` with `fieldsForm` `table` and `fence` respectively. | Test |
| FR-005-AC-3 | In a bundle holding the templates' declarations (the test corpus), every declaration extracts with no diagnostic, so no `semantic.unresolved-type` finding, and every non-kernel `type.target` starts with that bundle's `ix://<org>/<repo>/type/`. | Test |
| FR-005-AC-4 | Each template's `availability` states match its type: `fields` `available` for the six types that declare `fields` and `not_applicable` for `alert`, `runbook`, `maintenance_plan`, `stage_gate`, `cutover_plan`, `cutover`, `rollback` and `retirement`; `operations` `available` for `runbook`, `deployment` and `maintenance_plan`; `clauses` `available` for every template. | Test |
| FR-005-AC-5 | Every invalid case fails strict validation with findings carrying each line of its `expected-diagnostic.txt`, and at least the nine cases listed in Behavior are present. | Test |
| FR-005-AC-6 | Every template's H2 set equals a subset of the headings the manifest asserts for its type and includes every `required: true` heading. (Amended 2026-12-20: Quire reports a missing required heading, which the invalid cases check; it does not report an unasserted one, so the subset half is verified by inspection.) | Inspection |
| FR-005-AC-7 | The template for each of the nine types has no placeholder token and every asserted section body is non-empty. (Amended 2026-12-20: no Quire check observes placeholder text.) | Inspection |
| FR-005-AC-8 | Every template `title` matches the `Identifier` pattern, is unique across the templates, and is not a `KernelScalar` name; every template frontmatter carries `object` equal to `type`. (Amended 2026-12-20: the test corpus resolves every `Type` cell naming a template title, which FR-005-AC-3 checks; the rest is verified by inspection.) | Inspection |
| FR-005-AC-9 | The `sli` and `slo` templates each extract at least one field carrying `type.unit`, and the `incident` template extracts at least one `identity` field and one field whose `type.target` is `Timestamp`. | Test |
| FR-005-AC-10 | With the Quire CLI absent, every Quire test fails — none is skipped or reported green — with a message naming `make modules`. (Amended 2026-12-20: before, the Quire wheel and `poetry install`.) | Inspection |
| FR-005-AC-11 | The `Makefile` pins a full `quire-cli` commit, and the npm package ships no test tool. (Amended 2026-12-25: before, `tools/package.json` pinned a published `@agent-ix/quire-cli`, which lacks the checks of [FR-011](./FR-011-recovery-target-backup-and-drill.md).) | Inspection |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md), [FR-004](./FR-004-role-schemas.md); quoin FR-071/FR-072 (`ix://agent-ix/quoin/FR-071`, `ix://agent-ix/quoin/FR-072`); quire-rs FR-070/FR-071/FR-072
- **Upstream (unpinned neighbour contract)**: the `semantic.record-invalid` diagnostic this requirement's Outputs and FR-005-AC-1 depend on exists in quire-rs source but in no quire-rs acceptance criterion; `agent-ix/quire-rs#391` is where that record-validation contract, and the code naming it, are being settled.
- **Downstream**: `agent-ix/quire-contract-ir#52` and `agent-ix/filament-core-data#36` consume the templates read-only
