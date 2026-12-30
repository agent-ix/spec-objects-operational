import "@typespec/json-schema";
import "@agent-ix/semantic-core";

using TypeSpec.JsonSchema;
using AgentIx.Semantic.Core;

/**
 * Tier-2 operational object declaration schemas (agent-ix/spec-objects-operational#6).
 *
 * One model per operational object type this module contributes, each validating
 * that type's Quire declaration record (fields, relations, clauses,
 * operations; quire-rs FR-070..FR-072) with type-specific forbidden keys and item
 * rules, and no required key (FR-004, FR-006). Every grammar item is a `$ref` to
 * `@agent-ix/semantic-core` and is never redeclared here (FR-004-CON-1);
 * this namespace contributes archetype shapes only.
 *
 * The module's central distinction (FR-004): `Configuration`, `Migration`,
 * `Sli`, `Slo`, `Alert`, `Runbook`, and `Deployment` are *standing definitions*
 * — what a system is configured to do, promises, and how it is remediated.
 * `Incident` is the one *observed execution*, and the only model that
 * demands an occurrence identity or declares `evidence`. Every model is sealed
 * (`...Record<never>`), so no type can carry an accumulated observation, a
 * measured sample, a consumed error budget, or an applied-migration timestamp;
 * those live in the `agent-ix/quoin#267` evidence record family, which
 * `EvidenceRef` references and never copies.
 */
@jsonSchema("https://schemas.agent-ix.org/agent-ix/spec-objects-operational/")
namespace AgentIx.SpecObjects.Operational;

// ---------------------------------------------------------------------------
// Open marker models — `@contains` predicates only
// ---------------------------------------------------------------------------

/**
 * Open marker: a `FieldDecl` flagged as identity. Used only as the `@contains`
 * predicate for the "≥ 1 identity field" and "0 identity fields" item rules;
 * it is deliberately open so it matches any identity-flagged field.
 */
model IdentityField {
  identity: true;
}

/** Open marker: a `TypeRef` whose target is the kernel `Timestamp` scalar. */
model OccurrenceTypeRef {
  target: {
    kind: "KernelScalar";
    value: KernelScalar.Timestamp;
  };
}

/**
 * Open marker: a `FieldDecl` whose type targets `Timestamp` — the occurrence
 * time an observed-execution declaration must carry. Used as a `@contains`
 * predicate on `Incident.fields`.
 */
model OccurrenceField {
  type: OccurrenceTypeRef;
}

/** Open marker: a `TypeRef` carrying a unit symbol (quoin FR-071 `Type [unit]`). */
model UnitTypeRef {
  unit: UnitSymbol;
}

/**
 * Open marker: a `FieldDecl` whose type carries a unit — the typed measurement
 * an SLI or SLO declares. Used as a `@contains` predicate.
 */
model MeasuredField {
  type: UnitTypeRef;
}

// ---------------------------------------------------------------------------
// Closed vocabularies
// ---------------------------------------------------------------------------

/**
 * When a configuration parameter takes effect. The same closed set the
 * `configuration-scope` lint rule allows on the untyped `## Configuration`
 * table, so the typed and untyped forms cannot disagree.
 */
enum ConfigurationScope {
  creation,
  runtime,
  session,
}

/** How a migration can be undone. */
enum RollbackStrategy {
  reversible,
  forward_only,
  compensating,
}

/** How a new version replaces the running one. */
enum RolloutStrategy {
  recreate,
  rolling,
  blue_green,
  canary,
}

/** Threshold comparison of an alert condition. */
enum Comparator {
  lt,
  lte,
  gt,
  gte,
}

/** What a fired alert condition does. */
enum AlertSeverity {
  page,
  ticket,
  info,
}

/** The elapsed outage duration at which an impact is assessed. */
enum OutageHorizon {
  one_hour,
  four_hours,
  one_day,
  one_week,
}

/** Distinguishes a complete recovery plan from an incomplete drafting form. */
enum RecoveryPlanForm {
  recovery_plan,
  recovery_draft,
}

/** A kind of loss an outage can cause. */
enum OutageImpactKind {
  financial,
  safety,
  legal_duty,
  customer_service,
}

/** An exact non-negative decimal, kept as text to avoid binary rounding. */
@pattern("^(0|[1-9]\\d*)(\\.\\d+)?$")
scalar DecimalText extends string;

/** An uppercase three-letter currency code. */
@pattern("^[A-Z]{3}$")
scalar CurrencyCode extends string;

/** A version token assigned to a recovery plan. */
@pattern("^[A-Za-z0-9][A-Za-z0-9._+-]{0,63}$")
scalar PlanVersion extends string;

/** A full lowercase Git commit id: SHA-1 or SHA-256. */
@pattern("^([0-9a-f]{40}|[0-9a-f]{64})$")
scalar GitCommitId extends string;

/**
 * The shape of the operational evidence record an incident references.
 *
 * This is quoin FR-059's `record_shape` enum, copied as a *correspondence*
 * rather than invented here: a reference whose vocabulary does not match the
 * referenced family cannot name a real record. FR-059 owns the values; a
 * change there is a breaking change to this module.
 */
enum EvidenceRecordShape {
  standing_capability,
  exercise,
}

/**
 * A quoin FR-059 `record_id`.
 *
 * The pattern is FR-059's own `$defs/identity`, not a `SemanticId`: FR-059
 * identifies its records with a bare token (`artifact-store-capability`), and
 * a reference that only admits `ix://…` could not name most of the family it
 * claims to map to. An `ix://…` identity still matches, so a record that does
 * carry one is unaffected.
 */
@pattern("^[A-Za-z0-9][A-Za-z0-9._:/-]{0,127}$")
scalar EvidenceRecordId extends string;

/** A positive count of expected recovery minutes, authored in table cells. */
@pattern("^[1-9]\\d*$")
scalar PositiveMinutesText extends string;

// ---------------------------------------------------------------------------
// Support declaration models
// ---------------------------------------------------------------------------

/**
 * One parameter's scope.
 *
 * Reader rule JSON Schema cannot express (FR-004): `parameter` names a
 * `fields[].name` of the same record. It is stated for the extractor that
 * first populates `scopes` (agent-ix/quoin#335) and is not claimed as a
 * schema refusal.
 */
model ScopeAssignment {
  parameter: Identifier;
  scope: ConfigurationScope;
  ...Record<never>;
}

/** A migration's declared undo intent. Never its execution state. */
model RollbackDecl {
  strategy: RollbackStrategy;
  clause?: ClauseRef;
  doc?: string;
  ...Record<never>;
}

/** A deployment's declared release strategy and its undo intent. */
model RolloutDecl {
  strategy: RolloutStrategy;
  rollback?: RollbackDecl;
  doc?: string;
  ...Record<never>;
}

/**
 * A service-level objective: the SLI it reads, the target it promises, and the
 * window it promises it over. It carries no consumed error budget and no
 * measured sample; those are observations, and an observation is reached
 * through an `Incident` and its `evidence`, never through a key here.
 */
model ObjectiveDecl {
  sli: SemanticId;
  target: float64;
  unit?: UnitSymbol;

  @pattern("^P(?!$)(\\d+Y)?(\\d+M)?(\\d+W)?(\\d+D)?(T(?=\\d)(\\d+H)?(\\d+M)?(\\d+(\\.\\d+)?S)?)?$")
  window: string;

  ...Record<never>;
}

/**
 * One firing condition of an alert.
 *
 * Reader rule JSON Schema cannot express (FR-004): `sli` names an `sli`
 * artifact of the same bundle.
 */
model AlertCondition {
  name: Identifier;
  sli: SemanticId;
  comparator: Comparator;
  threshold: float64;

  @pattern("^P(?!$)(\\d+Y)?(\\d+M)?(\\d+W)?(\\d+D)?(T(?=\\d)(\\d+H)?(\\d+M)?(\\d+(\\.\\d+)?S)?)?$")
  window: string;

  severity: AlertSeverity;
  ...Record<never>;
}

/**
 * One channel through which feedback on released software reaches the
 * maintainer. `owner` is the person or role accountable for reviewing what
 * arrives; the channel carries no severity or acceptability.
 */
model FeedbackChannel {
  name: Identifier;
  owner: SemanticId;
  doc?: string;
  ...Record<never>;
}

/**
 * One ordered step of a runbook.
 *
 * Reader rule JSON Schema cannot express (FR-004): `operation` names an
 * `operations[].name` of the same record.
 */
model RunbookStep {
  name: Identifier;

  @minValue(1)
  order: int32;

  doc: string;
  operation?: Identifier;
  ...Record<never>;
}

/** One system restoration row in a recovery runbook. */
model RecoveryStep {
  @pattern("^[1-9]\\d*$")
  order: string;

  system: SemanticId;
  owner: SemanticId;
  stand_in: SemanticId;
  expected_minutes: PositiveMinutesText;
  check: LineText;
  ...Record<never>;
}

/** One actor and condition that authorize starting a recovery plan. */
model RecoveryAuthorization {
  authorized_by: SemanticId;
  start_condition: LineText;
  ...Record<never>;
}

/** What the last try of a manual workaround showed (FR-017). */
enum WorkaroundResult {
  passed,
  failed,
  not_tried: "not-tried",
}

/** The date of the last try, or `never`. */
@pattern("^(never|\\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\\d|3[01]))$")
scalar LastTried extends string;

/** A positive number of people, authored in table cells. */
@pattern("^[1-9]\\d*$")
scalar PositivePeopleText extends string;

/**
 * How one process goes on by hand while its systems are down. `never` stands
 * with `not-tried` only, and a date with the result of that try.
 */
@extension(
  "allOf",
  #[
    #{
      `if`: #{ properties: #{ last_tried: #{ `const`: "never" } }, required: #["last_tried"] },
      `then`: #{ properties: #{ result: #{ `const`: "not-tried" } } },
      `else`: #{ properties: #{ result: #{ `enum`: #["passed", "failed"] } } }
    },
  ]
)
model ManualWorkaround {
  process: SemanticId;
  workaround: LineText;
  lasts_minutes: PositiveMinutesText;
  last_tried: LastTried;
  result: WorkaroundResult;
  ...Record<never>;
}

/** One step of a manual workaround and the role that does it. */
model WorkaroundStep {
  process: SemanticId;

  @pattern("^[1-9]\\d*$")
  order: string;

  step: LineText;
  role: SemanticId;
  ...Record<never>;
}

/** Where the people of a process work when a site is closed. */
model WorkSite {
  process: SemanticId;
  if_closed: LineText;
  work_from: LineText;
  ...Record<never>;
}

/** The fewest people of one role that a process needs. */
model MinimumStaff {
  process: SemanticId;
  role: SemanticId;
  people: PositivePeopleText;
  ...Record<never>;
}

/**
 * Who to contact for a process, and where that list is kept.
 *
 * Reader rule JSON Schema cannot express (FR-017): `list_kept_at` that is the
 * address of a governed asset says that the list is on that system; any other
 * line is a place outside the systems.
 */
model ContinuityContact {
  process: SemanticId;
  contact: LineText;
  reason: LineText;
  list_kept_at: LineText;
  ...Record<never>;
}

/**
 * One copy of a recovery plan and where it is kept (FR-019).
 *
 * Reader rule JSON Schema cannot express: `kept_at` that is the address of a
 * governed asset says that the copy is on that system; any other line is a
 * place outside the systems.
 */
model PlanCopy {
  copy: LineText;
  kept_at: LineText;
  ...Record<never>;
}

/** An approval is tied to one explicitly named plan version. */
model RecoveryPlanApproval {
  approved_by: SemanticId;
  approved_version: PlanVersion;
  approved_at: UtcDateTime;
  ...Record<never>;
}

/**
 * A reference into the operational evidence record family that quoin FR-059 defines
 * (`agent-ix/quoin#267` is its closed epic).
 *
 * This is the module's single canonical mapping to that family: `Incident`
 * declares `evidence` and no other model does, and no model redeclares any
 * field of the referenced record. An incompatibility with that programme is
 * resolved by changing this reference, never by minting a second record family
 * here.
 */
model EvidenceRef {
  shape: EvidenceRecordShape;
  record: EvidenceRecordId;
  doc?: string;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Object-type declaration records — standing definitions
// ---------------------------------------------------------------------------

/**
 * Seals the standing definitions against an occurrence row.
 *
 * The seal (`...Record<never>`) refuses an *observation key*; it says nothing
 * about a `fields` row. Without this rule a `Migration` could declare
 * `applied_at : Timestamp` and a `Deployment` a `deployed_at : Timestamp`, and
 * the type would be an observed execution wearing a standing definition's
 * schema. `Incident` is the only model that admits an occurrence field, and it
 * demands one when `fields` is present. JSON Schema admits one `contains` per array, so this second
 * predicate rides an `allOf` clause; `minContains: 0` is required because the
 * keyword defaults to 1 and would otherwise contradict `maxContains: 0`.
 */

/**
 * A configuration: the tunable parameters of a configurable object. A
 * parameter set is keyed by the object it configures, not by itself, so it
 * carries no identity field. `relations` is forbidden by the seal.
 */
@extension(
  "allOf",
  #[#{
    properties: #{
      fields: #{ contains: #{ `$ref`: "OccurrenceField.json" }, minContains: 0, maxContains: 0 }
    }
  }]
)
model Configuration {
  @minItems(1)
  @contains(IdentityField)
  @minContains(0)
  @maxContains(0)
  fields?: FieldDecl[];

  scopes_decl?: ScopeAssignment[];
  configures?: SemanticId[];
  clauses?: ClauseRef[];
  operations?: OperationDecl[];
  ...Record<never>;
}

/**
 * A migration: a versioned change and the safety condition it preserves.
 *
 * `clauses` is optional; a migration that states no safety condition
 * states nothing a reviewer can check, so when present it needs one clause. The declaration carries rollback
 * *intent* (`rollback_decl`) and never execution state: no applied-at timestamp, no
 * row count, no database status. A consumer needing execution state reads it
 * through `migrates` or through an `Incident` that references the migration.
 * `relations` is forbidden by the seal.
 */
@extension(
  "allOf",
  #[#{
    properties: #{
      fields: #{ contains: #{ `$ref`: "OccurrenceField.json" }, minContains: 0, maxContains: 0 }
    }
  }]
)
model Migration {
  @minItems(1)
  @contains(IdentityField)
  @minContains(0)
  @maxContains(0)
  fields?: FieldDecl[];

  @minItems(1)
  clauses?: ClauseRef[];

  rollback_decl?: RollbackDecl;
  migrates?: SemanticId[];
  depends_on?: SemanticId[];
  operations?: OperationDecl[];
  ...Record<never>;
}

/**
 * A service level indicator: what is measured, in what unit.
 *
 * At least one field carries a `type.unit`, so the declaration references a
 * typed measurement rather than describing one in prose. `operations` is
 * forbidden by the seal: an SLI declares a measurement, not behaviour. Every
 * accumulated observation key is forbidden by the seal.
 */
@extension(
  "allOf",
  #[#{
    properties: #{
      fields: #{ contains: #{ `$ref`: "OccurrenceField.json" }, minContains: 0, maxContains: 0 }
    }
  }]
)
model Sli {
  @minItems(1)
  @contains(MeasuredField)
  fields?: FieldDecl[];

  measures?: SemanticId[];
  clauses?: ClauseRef[];
  ...Record<never>;
}

/**
 * A service level objective: the promise made over an SLI.
 *
 * `clauses` is optional; the objective is an invariant over the
 * indicator, expressed as a clause when present; `objective_decl` carries the same promise in
 * typed form once the extractor populates it. `operations` is forbidden by the
 * seal, and so is every consumed-budget or sample key.
 */
@extension(
  "allOf",
  #[#{
    properties: #{
      fields: #{ contains: #{ `$ref`: "OccurrenceField.json" }, minContains: 0, maxContains: 0 }
    }
  }]
)
model Slo {
  @minItems(1)
  @contains(MeasuredField)
  fields?: FieldDecl[];

  @minItems(1)
  clauses?: ClauseRef[];

  /** Kernel frontmatter form retained until Quire maps it into `objective_decl`. */
  target?: string;
  window?: string;
  objective_decl?: ObjectiveDecl;
  constrains?: SemanticId[];
  depends_on?: SemanticId[];
  ...Record<never>;
}

/**
 * An alert: a firing condition over an indicator.
 *
 * `fields` is forbidden by the seal — an alert declares a condition, not data.
 * `clauses` is optional and carries the condition when present; `conditions_decl` carries the
 * same condition in typed form once the extractor populates it.
 */
model Alert {
  @minItems(1)
  clauses?: ClauseRef[];

  conditions_decl?: AlertCondition[];
  escalates_to?: SemanticId[];
  references?: SemanticId[];
  operations?: OperationDecl[];
  ...Record<never>;
}

/**
 * A runbook: the operations an operator performs to remediate something.
 *
 * `fields` is forbidden by the seal — a runbook declares actions, not data.
 * `operations` is optional; `ordered_steps_decl` orders them once the extractor populates
 * it. Recovery-plan reader rules JSON Schema cannot express: every system,
 * owner, stand-in, authorized actor and approver relationship names an id in
 * its corresponding table column, and every table id has the matching
 * relationship for `recovery_plan`. A `recovery_draft` validates values it
 * contains but may omit those links; it is never counted as a recovery plan.
 * `plans_for` may name multiple recovery targets.
 */
@extension(
  "allOf",
  #[
    #{
      `if`: #{
        anyOf: #[
          #{ required: #["recovery_steps"] },
          #{ required: #["recovery_authorization"] },
          #{ required: #["approval"] },
          #{ required: #["plan_copies"] },
          #{ required: #["manual_workarounds"] },
          #{ required: #["workaround_steps"] },
          #{ required: #["work_sites"] },
          #{ required: #["minimum_staff"] },
          #{ required: #["contacts"] },
        ]
      },
      `then`: #{ required: #["plan_form"], properties: #{ plan_form: #{ `enum`: #["recovery_plan", "recovery_draft"] } } }
    },
    #{
      `if`: #{ required: #["approval"] },
      `then`: #{ required: #["plan_form"], properties: #{ plan_form: #{ `const`: "recovery_plan" } } }
    },
    #{
      dependentRequired: #{
        approval: #["version"],
        manual_workarounds: #["workaround_steps"],
        workaround_steps: #["manual_workarounds"],
      }
    },
  ]
)
model Runbook {
  plan_form?: RecoveryPlanForm;

  @minItems(1)
  operations?: OperationDecl[];

  ordered_steps_decl?: RunbookStep[];

  /** Read from `## Restore Order`. */
  @minItems(1)
  restore_order?: RestoreStep[];

  /** Optional recovery plan extension; ordinary runbooks need none of it. */
  @minItems(1)
  recovery_steps?: RecoveryStep[];

  /** Optional actors and conditions that may start the recovery plan. */
  @minItems(1)
  recovery_authorization?: RecoveryAuthorization[];

  /** Version used by the recovery plan and its optional approval. */
  version?: PlanVersion;

  /** Absent on a draft. Readers must match this version to `version`. */
  @minItems(1)
  @maxItems(1)
  approval?: RecoveryPlanApproval[];

  /** Where the copies of the plan are kept (FR-019). */
  @minItems(1)
  plan_copies?: PlanCopy[];

  /** Optional continuity parts of a plan (FR-017), one group per process. */
  @minItems(1)
  manual_workarounds?: ManualWorkaround[];

  @minItems(1)
  workaround_steps?: WorkaroundStep[];

  @minItems(1)
  work_sites?: WorkSite[];

  @minItems(1)
  minimum_staff?: MinimumStaff[];

  @minItems(1)
  contacts?: ContinuityContact[];
  remediates?: SemanticId[];
  clauses?: ClauseRef[];
  ...Record<never>;
}

/**
 * A maintenance plan: how feedback on released software is received,
 * documented and evaluated, and how a modification is made.
 *
 * `fields` is forbidden by the seal — a plan declares procedures, not data.
 * `operations` is optional and has at least one item when present. The plan
 * records who is accountable (`responsible_decl`, `FeedbackChannel.owner`) and
 * assigns no score, class or acceptability.
 */
model MaintenancePlan {
  @minItems(1)
  operations?: OperationDecl[];

  maintains_decl?: SemanticId[];
  responsible_decl?: SemanticId[];
  feedback_channels_decl?: FeedbackChannel[];
  clauses?: ClauseRef[];
  ...Record<never>;
}

/**
 * A deployment: a released, running instance of a deployable and its lifecycle
 * operations.
 *
 * `fields` carries the release identity, so at least one row is an identity
 * field; `operations` carries the lifecycle actions (deploy, roll back, scale)
 * and has at least one item. `rollout_decl` is the declared release strategy, never
 * an executed rollout.
 */
@extension(
  "allOf",
  #[#{
    properties: #{
      fields: #{ contains: #{ `$ref`: "OccurrenceField.json" }, minContains: 0, maxContains: 0 }
    }
  }]
)
model Deployment {
  @minItems(1)
  @contains(IdentityField)
  fields?: FieldDecl[];

  @minItems(1)
  operations?: OperationDecl[];

  rollout_decl?: RolloutDecl;
  deploys?: SemanticId[];
  depends_on?: SemanticId[];
  relations?: RelationDecl[];
  clauses?: ClauseRef[];
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Object-type declaration record — the one observed execution
// ---------------------------------------------------------------------------

/**
 * An incident: something that happened.
 *
 * This is the module's one observed-execution type and the only model that
 * demands an occurrence identity when `fields` is present — at least one identity field (which
 * incident it was) and at least one `Timestamp` field (when it was). The
 * second `contains` predicate is expressed through `allOf`, because JSON
 * Schema admits one `contains` per array.
 *
 * `Incident` is also the only model that declares `evidence_decl`, which is what
 * makes the operational evidence mapping canonical: exactly one key on exactly
 * one type, referencing that family's records by `SemanticId` and copying none
 * of their fields.
 */
@extension(
  "allOf",
  #[#{ properties: #{ fields: #{ contains: #{ `$ref`: "OccurrenceField.json" } } } }]
)
model Incident {
  @minItems(1)
  @contains(IdentityField)
  fields?: FieldDecl[];

  @pattern("^reporting-clock/v1$")
  reporting_clock_schema?: string;

  clock_evidence_schema?: "clock-events/v1";

  evidence_decl?: EvidenceRef[];
  hazards_decl?: SemanticId[];
  anomalies_decl?: SemanticId[];
  correlates?: SemanticId[];
  breaches?: SemanticId[];
  triggers?: SemanticId[];
  clauses?: ClauseRef[];
  operations?: OperationDecl[];
  ...Record<never>;
}

// The extracted rows join cells with tabs, which can also occur inside a cell.
// Check the authored headers and their separator lines instead.
const noticeSeparator = "\\r?\\n\\|?[^\\S\\r\\n]*[-:]+(?:[^\\S\\r\\n]*\\|[^\\S\\r\\n]*[-:]+)*[^\\S\\r\\n]*\\|?[^\\S\\r\\n]*(?:\\r?\\n|$)";
const noticePipe = "[ \\t]*\\|[ \\t]*";
const typedNoticeHeader = " {0,3}\\|?[ \\t]*Recipient${noticePipe}Kind${noticePipe}Stage${noticePipe}Due${noticePipe}Sent${noticePipe}Reference${noticePipe}Recipient identity${noticePipe}Confirmed by${noticePipe}Receipt received at${noticePipe}Receipt reference${noticePipe}Confirmed recipient identity${noticePipe}Receipt recipient identity${noticePipe}Receipt incident${noticePipe}Receipt stage${noticePipe}Receipt notice reference${noticePipe}Confirmation incident${noticePipe}Confirmation stage${noticePipe}Confirmation notice reference[ \\t]*\\|?[ \\t]*";
// Skip fenced examples. Outside a fence, a pipe-delimited line immediately
// above a separator must carry the exact typed header.
const backtickClose = " {0,3}\\k<backticks>`*[ \\t]*(?:\\r?\\n|$)";
const tildeClose = " {0,3}\\k<tildes>~*[ \\t]*(?:\\r?\\n|$)";
const backtickFence = " {0,3}(?<backticks>`{3,})[^`\\r\\n]*\\r?\\n(?:(?!${backtickClose})[^\\r\\n]*\\r?\\n)*${backtickClose}";
const tildeFence = " {0,3}(?<tildes>~{3,})(?!~)[^\\r\\n]*\\r?\\n(?:(?!${tildeClose})[^\\r\\n]*\\r?\\n)*${tildeClose}";
const ordinaryNoticeLine = "(?![^\\r\\n]*\\|[^\\r\\n]*${noticeSeparator})(?:[^\\r\\n]*\\r?\\n|[^\\r\\n]+$)";
const typedNoticeSection = "^(?:${backtickFence}|${tildeFence}|${typedNoticeHeader}${noticeSeparator}|${ordinaryNoticeLine})*$";

/** Validates the extracted Incident evidence beside its frontmatter declaration. */
@extension(
  "dependentRequired",
  #{
    notices_table_section: #["notices"],
    notice_recipient_identities: #["clock_evidence_schema"],
    clock_events_table_section: #["clock_events", "clock_evidence_schema"],
    clock_facts_table_section: #["clock_facts", "clock_evidence_schema"]
  }
)
@extension("if", #{ required: #["clock_evidence_schema"] })
@extension(
  "then",
  #{
    properties: #{
      notices_table_section: #{ pattern: typedNoticeSection },
      notices_headings: #{ maxItems: 1 }
    }
  }
)
model IncidentEvidenceRecord {
  clock_evidence_schema?: "clock-events/v1";
  notices?: string[];
  notices_table_section?: string;
  notices_headings?: string[];
  notice_recipient_identities?: string[];
  clock_events?: string[];
  clock_events_table_section?: string;
  clock_facts?: string[];
  clock_facts_table_section?: string;
}

// ---------------------------------------------------------------------------
// Object-type declaration records — move and retirement records (FR-008)
//
// Each key is read by `record-sections` from the `##` section of its name.
// ---------------------------------------------------------------------------

/** A non-empty value or statement. */
@minLength(1)
scalar RecordText extends string;

/** A calendar date, `YYYY-MM-DD`. */
@pattern("^\\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\\d|3[01])$")
scalar RecordDate extends string;

enum StageStatus {
  open,
  closed,
}

enum CriterionMet {
  yes,
  no,
}

/** What the approver decided at a stage gate. */
enum GateDecision {
  approved,
  rejected,
  deferred,
}

/** Whether a cut-over was allowed to proceed. */
enum CutoverDecision {
  go,
  `no-go`,
}

/** Whether a rollback was done for real or practised. */
enum RollbackMode {
  executed,
  rehearsal,
}

/** What was done with data of a retired system. */
enum DataAction {
  retained,
  destroyed,
}

/** One entry or exit criterion and whether it was met. */
model Criterion {
  criterion: RecordText;
  met: CriterionMet;
  ...Record<never>;
}

/** A dated reference to evidence held elsewhere. */
model DatedReference {
  reference: RecordText;
  date: RecordDate;
  ...Record<never>;
}

/** A reader of a retired system and when it was confirmed gone. */
model DepartedReader {
  reader: RecordText;
  confirmed_gone: RecordDate;
  ...Record<never>;
}

/** What happened to one body of data, and the named rule that says so. */
model DataDisposition {
  data: RecordText;
  action: DataAction;
  rule: RecordText;
  ...Record<never>;
}

/** One access that was removed. */
model RemovedAccess {
  access: RecordText;
  removed_on: RecordDate;
  ...Record<never>;
}

/**
 * One part that stays if the work stops after a stage: whether it runs, whether
 * it can be used without the stages that never came, and what of it is
 * unfinished. `unfinished` is left empty when nothing is.
 */
model LeftInPlace {
  part: RecordText;
  runs: "yes" | "no";
  usable_alone: "yes" | "no";
  unfinished?: RecordText;
  ...Record<never>;
}

/**
 * A stage of a move and the gate that closes it. A `closed` stage carries its
 * gate evidence, decision and approver.
 */
@extension(
  "allOf",
  #[#{
    `if`: #{ properties: #{ stage_status: #{ `const`: "closed" } }, required: #["stage_status"] },
    `then`: #{ required: #["gate_evidence", "decision", "approver"] }
  }]
)
model StageGate {
  stage_status: StageStatus;

  @minItems(1)
  entry_criteria: Criterion[];

  @minItems(1)
  exit_criteria: Criterion[];

  @minItems(1)
  gate_evidence?: DatedReference[];

  decision?: GateDecision;
  approver?: RecordText;

  /** What stays in place if the work stops after this stage. */
  @minItems(1)
  left_in_place?: LeftInPlace[];

  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

/**
 * One row of a plan's `## Switch Steps` or `## Way Back Steps` table. Rows with
 * a lower `order` are done first.
 */
model PlannedStep {
  @pattern("^[1-9]\\d*$")
  order: string;

  step: RecordText;
  ...Record<never>;
}

/**
 * A switch that is still ahead and the way back from it. It holds no approver,
 * decision or proof: the switch and the return, once done or rehearsed, are a
 * `Cutover` and a `Rollback` that name this plan.
 */
model CutoverPlan {
  planned_date?: RecordDate;
  state_before: RecordText;
  state_after: RecordText;

  @minItems(1)
  switch_steps?: PlannedStep[];

  /** The snapshot, version or state the way back returns to. */
  return_point: RecordText;

  @minItems(1)
  way_back_steps: PlannedStep[];

  /** The last moment or event at which the way back still works. */
  point_of_no_return: RecordText;

  /** What will happen to the writes made on the new system. */
  new_system_writes: RecordText;

  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

/** A dated switch from one state to another, with the point to return to. */
model Cutover {
  date: RecordDate;
  approver: RecordText;
  state_before: RecordText;
  state_after: RecordText;
  decision: CutoverDecision;
  rollback_point: RecordText;
  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

/** A return to an earlier point, executed or rehearsed, and its proof. */
model Rollback {
  mode: RollbackMode;
  date: RecordDate;
  approver: RecordText;
  return_point: RecordText;
  new_system_writes: RecordText;

  @minItems(1)
  proof: DatedReference[];

  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

/** A system switched off: who stopped reading it, its data and its access. */
model Retirement {
  date: RecordDate;
  approver: RecordText;
  retired_system: RecordText;

  @minItems(1)
  readers: DepartedReader[];

  @minItems(1)
  data_disposition: DataDisposition[];

  @minItems(1)
  access_removed: RemovedAccess[];

  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Recovery records (FR-011)
//
// A value that a check compares is a frontmatter key, declared again in the
// type's `...Frontmatter` model: a manifest check reads frontmatter only.
// Links are frontmatter `relationships`, because Quire builds its edges from
// them; the `...Frontmatter` models count them. Durations are whole minutes or
// days. A system, its dependencies and its owner are a governance
// `governed_asset`; a plan and its steps are a `runbook`.
// ---------------------------------------------------------------------------

/** A single line holding at least one non-whitespace character. */
@minLength(1)
@pattern("^(?=.*\\S)[^\\r\\n]+$")
scalar LineText extends string;

/** A UTC date-time with seconds, as RFC 3339 writes it: `2026-03-14T02:00:00Z`. */
@pattern("^\\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\\d|3[01])T([01]\\d|2[0-3]):[0-5]\\d:[0-5]\\d(\\.\\d+)?Z$")
scalar UtcDateTime extends string;

/** A UTC calendar date or a UTC date-time. */
@pattern("^\\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\\d|3[01])(T([01]\\d|2[0-3]):[0-5]\\d:[0-5]\\d(\\.\\d+)?Z)?$")
scalar UtcDateOrDateTime extends string;

/** A whole number of minutes or days, zero or more. */
@minValue(0)
scalar WholeAmount extends int32;

/** A whole number of minutes or days, at least one. */
@minValue(1)
scalar PositiveAmount extends int32;

/** Where a drill record came from. */
enum DrillRecordSource {
  exercise,
  imported,
}

/** The outcome of a check or of a drill. */
enum PassFail {
  passed,
  failed,
}

/** The outcome of one drill step. */
enum StepResult {
  passed,
  failed,
  `not-run`,
}

/**
 * From the date the drill's result holds to the date the next test is due.
 *
 * Reader rules JSON Schema cannot express: `start` is at or after the drill's
 * `ended`, and `end` is after `start` and no later than `ended` plus the
 * target's `test_interval_days`.
 */
model DrillValidity {
  start: UtcDateOrDateTime;
  end: UtcDateOrDateTime;
  ...Record<never>;
}

/**
 * One row of a drill's `## Steps` table. `finished_at` is left empty for a step
 * that did not run.
 */
model DrillStep {
  step: LineText;
  result: StepResult;
  finished_at?: UtcDateTime | "";
  ...Record<never>;
}

/** One row of a drill's `## Corrective Actions` table. */
model CorrectiveAction {
  action: LineText;
  reference: LineText;
  ...Record<never>;
}

/**
 * One row of a runbook's `## Restore Order` table. Rows with a lower `order`
 * are restored first; `system` names a governed asset by id or `ix://` address.
 */
model RestoreStep {
  @pattern("^[1-9]\\d*$")
  order: string;

  system: LineText;
  ...Record<never>;
}

/** Frontmatter relationship as authored before Quire resolves its target. */
model AuthoredLink {
  type: Identifier;
  target: LineText;
  ...Record<never>;
}

/**
 * How long a system may be down and how much data it may lose.
 *
 * Reader rule JSON Schema cannot express: if `supported_by` is present, its
 * outage-cost record's `assesses_outage_for` target must equal `target_for`.
 */
model RecoveryTarget {
  max_downtime_minutes: WholeAmount;
  max_data_loss_minutes: WholeAmount;
  test_interval_days: PositiveAmount;

  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

/** A quantified impact at one point in an outage. */
@extension(
  "allOf",
  #[
    #{ dependentRequired: #{ amount: #["currency"], currency: #["amount"] } }
  ]
)
model OutageImpact {
  horizon: OutageHorizon;
  kind: OutageImpactKind;
  loss: LineText;
  amount?: DecimalText;
  currency?: CurrencyCode;
  ...Record<never>;
}

/**
 * The assessed losses for one system or service at four outage horizons.
 * Each horizon has at least one impact row. Amount and currency occur together
 * when an impact is quantified financially; non-financial losses need no
 * amount. The assessed actor and system are frontmatter relationships.
 */
@extension(
  "allOf",
  #[
    #{
      properties: #{ impacts: #{ contains: #{ properties: #{ horizon: #{ `const`: "one_hour" } }, required: #["horizon"] }, minContains: 1 } }
    },
    #{
      properties: #{ impacts: #{ contains: #{ properties: #{ horizon: #{ `const`: "four_hours" } }, required: #["horizon"] }, minContains: 1 } }
    },
    #{
      properties: #{ impacts: #{ contains: #{ properties: #{ horizon: #{ `const`: "one_day" } }, required: #["horizon"] }, minContains: 1 } }
    },
    #{
      properties: #{ impacts: #{ contains: #{ properties: #{ horizon: #{ `const`: "one_week" } }, required: #["horizon"] }, minContains: 1 } }
    }
  ]
)
model OutageCost {
  @minItems(4)
  impacts: OutageImpact[];
  assessed_on: RecordDate;
  ...Record<never>;
}

/**
 * A backup of one system or of one encryption key: where it is, the key it needs
 * and its last check.
 */
@extension(
  "allOf",
  #[
    #{ dependentRequired: #{ checked_on: #["check_result"], check_result: #["checked_on"] } }
  ]
)
model Backup {
  interval_minutes: PositiveAmount;
  retention_days: PositiveAmount;
  checked_on?: RecordDate;
  check_result?: PassFail;
  location: LineText;
  key: LineText;
  key_held_at: LineText;

  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

/**
 * One recovery drill of one system. A passed drill has every step passed; a
 * failed drill states its corrective actions. A later drill is a new record.
 *
 * Reader rule JSON Schema cannot express: `ended` is not before `started`.
 */
@extension(
  "allOf",
  #[
    #{
      `if`: #{ properties: #{ result: #{ `const`: "passed" } }, required: #["result"] },
      `then`: #{
        properties: #{
          steps: #{ items: #{ properties: #{ result: #{ `const`: "passed" } } } },
        },
      },
    },
    #{
      `if`: #{ properties: #{ result: #{ `const`: "failed" } }, required: #["result"] },
      `then`: #{ required: #["corrective_actions"] },
    }
  ]
)
model RecoveryDrill {
  record_source: DrillRecordSource;
  environment: LineText;
  started: UtcDateTime;
  ended: UtcDateTime;
  result: PassFail;
  measured_downtime_minutes: WholeAmount;
  measured_data_loss_minutes: WholeAmount;
  validity_interval: DrillValidity;

  /** Full SHA-1 or SHA-256 Git commit id of the released software restored. */
  restored_release_commit?: GitCommitId;

  @minItems(1)
  steps: DrillStep[];

  @minItems(1)
  corrective_actions?: CorrectiveAction[];

  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

/** What somebody has to do when an incident happens. */
enum IncidentDuty {
  declare,
  decide,
  `tell-customers`,
  `tell-authorities`,
  `tell-suppliers`,
  `tell-staff`,
}

/** The address of a record, or `none` when nobody stands in. */
@pattern("^(none|ix://[^\\s|]+)$")
scalar StandInAddress extends string;

/** One duty, the role that has it and the role that stands in. */
model IncidentRole {
  duty: IncidentDuty;
  role: SemanticId;
  stand_in: StandInAddress;
  ...Record<never>;
}

/**
 * A reporting regime that can apply. `regime` is the key that a clause pack
 * gives it, or `none`. The pack holds the stages, recipients and deadlines, and
 * the plan repeats none of them.
 */
model IncidentRegime {
  regime: LineText;
  applies_because: LineText;
  ...Record<never>;
}

/** Who does what when an incident happens, decided beforehand (FR-018). */
model IncidentPlan {
  version?: PlanVersion;

  @minItems(1)
  duties: IncidentRole[];

  @minItems(1)
  reporting_regimes?: IncidentRegime[];

  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

/**
 * One exercise of an incident plan. A passed exercise has every step passed; a
 * failed one states its corrective actions. A later exercise is a new record.
 */
@extension(
  "allOf",
  #[
    #{
      `if`: #{ properties: #{ result: #{ `const`: "passed" } }, required: #["result"] },
      `then`: #{
        properties: #{
          steps: #{ items: #{ properties: #{ result: #{ `const`: "passed" } } } },
        },
      },
    },
    #{
      `if`: #{ properties: #{ result: #{ `const`: "failed" } }, required: #["result"] },
      `then`: #{ required: #["corrective_actions"] },
    }
  ]
)
model IncidentExercise {
  record_source: DrillRecordSource;
  started: UtcDateTime;
  ended: UtcDateTime;
  result: PassFail;

  /** What was played, in one line. */
  scenario: LineText;

  @minItems(1)
  steps: DrillStep[];

  @minItems(1)
  corrective_actions?: CorrectiveAction[];

  @minItems(1)
  clauses?: ClauseRef[];

  ...Record<never>;
}

/** Frontmatter Quire reads for an incident plan before extraction. */
model IncidentPlanFrontmatter {
  type?: "incident_plan";
  object: "incident_plan";
  version?: PlanVersion;

  /** At least one `responds_for` and one `hands_over_to`. */
  @extension(
    "allOf",
    #[
      #{ contains: #{ properties: #{ `type`: #{ `const`: "responds_for" } }, required: #["type"] } },
      #{ contains: #{ properties: #{ `type`: #{ `const`: "hands_over_to" } }, required: #["type"] } }
    ]
  )
  relationships: AuthoredLink[];
}

/** Frontmatter Quire reads for an incident exercise before extraction. */
model IncidentExerciseFrontmatter {
  type?: "incident_exercise";
  object: "incident_exercise";
  record_source: DrillRecordSource;
  started: UtcDateTime;
  ended: UtcDateTime;
  result: PassFail;
  scenario: LineText;

  /** Exactly one `exercises` and at least one `took_part`. */
  @extension(
    "allOf",
    #[
      #{
        contains: #{ properties: #{ `type`: #{ `const`: "exercises" } }, required: #["type"] },
        minContains: 1,
        maxContains: 1,
      },
      #{ contains: #{ properties: #{ `type`: #{ `const`: "took_part" } }, required: #["type"] } }
    ]
  )
  relationships: AuthoredLink[];
}

/** Frontmatter Quire reads for a recovery target before extraction. */
model RecoveryTargetFrontmatter {
  type?: "recovery_target";
  object: "recovery_target";
  max_downtime_minutes: WholeAmount;
  max_data_loss_minutes: WholeAmount;
  test_interval_days: PositiveAmount;

  /** Exactly one `target_for`, at least one `set_by`, and at most one `supported_by`. */
  @extension(
    "allOf",
    #[
      #{
        contains: #{ properties: #{ `type`: #{ `const`: "target_for" } }, required: #["type"] },
        minContains: 1,
        maxContains: 1,
      },
      #{ contains: #{ properties: #{ `type`: #{ `const`: "set_by" } }, required: #["type"] } },
      #{ contains: #{ properties: #{ `type`: #{ `const`: "supported_by" } }, required: #["type"] }, minContains: 0, maxContains: 1 }
    ]
  )
  relationships: AuthoredLink[];
}

/** Open frontmatter field used to scope optional recovery-plan link rules. */
model RunbookFrontmatter {
  plan_form?: RecoveryPlanForm;
}

/** Frontmatter Quire reads for an outage cost before extraction. */
model OutageCostFrontmatter {
  type?: "outage_cost";
  object: "outage_cost";
  assessed_on: RecordDate;

  /** Exactly one system and one assessor, using the module-specific verb. */
  @extension(
    "allOf",
    #[
      #{ contains: #{ properties: #{ `type`: #{ `const`: "assesses_outage_for" } }, required: #["type"] }, minContains: 1, maxContains: 1 },
      #{ contains: #{ properties: #{ `type`: #{ `const`: "assessed_by" } }, required: #["type"] }, minContains: 1, maxContains: 1 }
    ]
  )
  relationships: AuthoredLink[];
}

/** Frontmatter Quire reads for a backup before extraction. */
model BackupFrontmatter {
  type?: "backup";
  object: "backup";
  interval_minutes: PositiveAmount;
  retention_days: PositiveAmount;
  checked_on?: RecordDate;
  check_result?: PassFail;

  /** Exactly one `backs_up`. */
  @extension(
    "allOf",
    #[
      #{
        contains: #{ properties: #{ `type`: #{ `const`: "backs_up" } }, required: #["type"] },
        minContains: 1,
        maxContains: 1,
      }
    ]
  )
  relationships: AuthoredLink[];
}

/** Frontmatter Quire reads for a recovery drill before extraction. */
model RecoveryDrillFrontmatter {
  type?: "recovery_drill";
  object: "recovery_drill";
  record_source: DrillRecordSource;
  environment: LineText;
  started: UtcDateTime;
  ended: UtcDateTime;
  result: PassFail;
  measured_downtime_minutes: WholeAmount;
  measured_data_loss_minutes: WholeAmount;
  validity_interval: DrillValidity;

  /** Optional full SHA-1 or SHA-256 Git commit id of the released software restored. */
  restored_release_commit?: GitCommitId;

  /**
   * Exactly one each of `drills`, `follows`, `restores_from` and
   * `measured_against`, and at least one `performed_by`.
   */
  @extension(
    "allOf",
    #[
      #{
        contains: #{ properties: #{ `type`: #{ `const`: "drills" } }, required: #["type"] },
        minContains: 1,
        maxContains: 1,
      },
      #{
        contains: #{ properties: #{ `type`: #{ `const`: "follows" } }, required: #["type"] },
        minContains: 1,
        maxContains: 1,
      },
      #{
        contains: #{ properties: #{ `type`: #{ `const`: "restores_from" } }, required: #["type"] },
        minContains: 1,
        maxContains: 1,
      },
      #{
        contains: #{ properties: #{ `type`: #{ `const`: "measured_against" } }, required: #["type"] },
        minContains: 1,
        maxContains: 1,
      },
      #{ contains: #{ properties: #{ `type`: #{ `const`: "performed_by" } }, required: #["type"] } }
    ]
  )
  relationships: AuthoredLink[];
}
