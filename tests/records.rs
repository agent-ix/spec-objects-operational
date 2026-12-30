//! What Quire extracts from the valid corpus: typed fields resolved in the
//! bundle, availability per object type, the table and `sysml` forms, the
//! measurement and occurrence rows, and the optional sections.

mod support;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::fs;
use std::process::Command;

use support::{
    copy_tree, corpus_findings, extract_semantic, fixtures, members, module_args, quire, root,
    scratch, validate,
};

/// The corpus's own package: a type cell that names a declaration resolves here.
const TYPE_PREFIX: &str = "ix://example-org/example-kb/type/";

const KERNEL_SCALARS: [&str; 11] = [
    "UUID",
    "Boolean",
    "Integer",
    "Float32",
    "Float64",
    "Decimal",
    "String",
    "Timestamp",
    "Duration",
    "Bytes",
    "JsonObject",
];

/// Every operational declaration in the valid corpus, with its object type.
const DECLARATIONS: [(&str, &str); 28] = [
    ("spec/configuration.md", "configuration"),
    ("spec/configuration-sysml.md", "configuration"),
    ("spec/configuration-without-properties.md", "configuration"),
    ("spec/migration.md", "migration"),
    ("spec/migration-without-invariants.md", "migration"),
    ("spec/sli.md", "sli"),
    ("spec/sli-sysml.md", "sli"),
    ("spec/sli-without-properties.md", "sli"),
    ("spec/slo.md", "slo"),
    ("spec/slo-without-invariants.md", "slo"),
    ("spec/alert.md", "alert"),
    ("spec/alert-without-invariants.md", "alert"),
    ("spec/runbook.md", "runbook"),
    ("spec/runbook-without-operations.md", "runbook"),
    ("spec/incident.md", "incident"),
    ("spec/incident-without-properties.md", "incident"),
    ("spec/deployment.md", "deployment"),
    ("spec/deployment-sysml.md", "deployment"),
    ("spec/deployment-without-operations.md", "deployment"),
    ("spec/maintenance_plan.md", "maintenance_plan"),
    ("spec/incident-reporting-clock-v1.md", "incident"),
    ("spec/stage_gate.md", "stage_gate"),
    ("spec/stage_gate-open.md", "stage_gate"),
    ("spec/cutover_plan.md", "cutover_plan"),
    ("spec/cutover_plan-required-only.md", "cutover_plan"),
    ("spec/cutover.md", "cutover"),
    ("spec/rollback.md", "rollback"),
    ("spec/retirement.md", "retirement"),
];

fn record(document: &str) -> Value {
    let semantic = extract_semantic(&fixtures().join("valid"), document);
    assert_eq!(semantic["diagnostics"], json!([]), "{document}: {semantic}");
    semantic
}

fn fields(semantic: &Value) -> &[Value] {
    semantic["fields"].as_array().map_or(&[], Vec::as_slice)
}

fn targets_timestamp(field: &Value) -> bool {
    field["type"]["target"] == json!({ "kind": "KernelScalar", "value": "Timestamp" })
}

fn extracted_document(path: &std::path::Path) -> Value {
    let output = Command::new(quire())
        .args(["extract"])
        .arg(path)
        .args(module_args())
        .output()
        .expect("run quire extract");
    assert!(
        output.status.success(),
        "quire extract failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("quire extract prints JSON")
}

fn vulnerability_test_module_args() -> Vec<String> {
    let args = module_args();
    let mut filtered = Vec::new();
    for pair in args.as_chunks::<2>().0 {
        let path = std::path::Path::new(&pair[1]);
        let is_installed_security =
            fs::read_to_string(path.join("manifest.yaml")).is_ok_and(|manifest| {
                manifest
                    .lines()
                    .any(|line| line == "name: spec-objects-security")
            });
        if !is_installed_security {
            filtered.extend(pair.iter().cloned());
        }
    }
    filtered.push("--module".to_string());
    filtered.push(
        root()
            .join("tests/fixtures/modules/spec-objects-operational-test-security")
            .display()
            .to_string(),
    );
    filtered
}

/// Implements: FR-005-AC-3, FR-003-AC-4.
#[test]
fn every_declaration_extracts_clean_with_resolved_types() {
    for (document, _) in DECLARATIONS {
        let semantic = record(document);
        for field in fields(&semantic) {
            let target = &field["type"]["target"];
            match target["kind"].as_str() {
                Some("KernelScalar") => assert!(
                    KERNEL_SCALARS.contains(&target["value"].as_str().unwrap_or_default()),
                    "{document}: {target}"
                ),
                Some("SemanticId") => assert!(
                    target["value"]
                        .as_str()
                        .is_some_and(|v| v.starts_with(TYPE_PREFIX)),
                    "{document}: {target}"
                ),
                _ => panic!("{document}: unexpected target {target}"),
            }
        }
    }
}

#[trace("FR-007-AC-5")]
#[test]
fn incident_notice_and_recovery_rows_are_extracted_in_order() {
    let extracted = extracted_document(&fixtures().join("valid/spec/incident.md"));
    let record = &extracted["extraction"]["records"][0];
    let notices = record["notices"].as_array().expect("notice rows");
    let recovery = record["recovery"].as_array().expect("recovery rows");

    assert_eq!(
        notices.len(),
        2,
        "all notice rows are extracted: {notices:?}"
    );
    assert_eq!(
        notices[0].as_str(),
        Some(
            "Affected customers\tcustomer\t2026-01-14T15:12Z\t2026-01-14T10:05Z\tStatus page post"
        )
    );
    assert_eq!(
        notices[1].as_str(),
        Some(
            "Internal leadership\tinternal\t2026-01-14T10:12Z\t2026-01-14T09:40Z\tIncident channel"
        )
    );
    assert_eq!(
        recovery.len(),
        2,
        "all recovery rows are extracted: {recovery:?}"
    );
    assert_eq!(
        recovery[0].as_str(),
        Some(
            "Revert the configuration change and reload\t2026-01-14T09:33Z\tSuccess ratio above target for 15 minutes\tpassed"
        )
    );
    assert_eq!(
        recovery[1].as_str(),
        Some(
            "Re-run the uploads that failed\t2026-01-14T11:00Z\tUpload error count back to zero\tpassed"
        )
    );
}

#[trace("FR-007-AC-5", "FR-007-AC-10")]
#[test]
fn typed_incident_clock_evidence_is_valid_and_extracts_in_authored_order() {
    let corpus = fixtures().join("valid");
    let outcome = validate(&corpus);
    assert!(outcome.success, "{}", outcome.lines.join("\n"));

    let extracted = extracted_document(&corpus.join("spec/incident-clock-events-v1.md"));
    let record = &extracted["extraction"]["records"][0];
    assert_eq!(record["clock_evidence_schema"], "clock-events/v1");
    assert_eq!(
        record["clock_events"],
        json!([
            "Detected at\tINC-8:detected:2027-01-28T09:00:00Z\t2027-01-28T09:00:00Z",
            "Notice sent: NIS2 early warning\tINC-8:notice:warning-001:2027-01-29T09:30:00Z\t2027-01-29T09:30:00Z"
        ])
    );
    assert_eq!(
        record["clock_facts"],
        json!(["Detected at\t2027-01-28T09:00:00Z"])
    );
    assert_eq!(
        record["notices"],
        json!([
            "Stand-in\tCSIRT\tauthority\tNIS2 early warning\t2027-01-29T10:00:00Z\t2027-01-29T09:30:00Z\twarning-001\tstand-in-csirt\tOperator\t2027-01-29T09:40:00Z\treceipt-001\tstand-in-csirt\tstand-in-csirt\tINC-8\tNIS2 early warning\twarning-001\tINC-8\tNIS2 early warning\twarning-001",
            "Operator customers\tcustomer\tNIS2 recipient notice\tnone\tnone\tnone\toperator-customers\tnone\tnone\tnone\tnone\tnone\tnone\tnone\tnone\tnone\tnone\tnone"
        ])
    );
}

#[trace("FR-007-AC-7", "FR-007-AC-8", "FR-007-AC-9")]
#[test]
fn reporting_clock_rows_and_repeated_notice_stages_are_extracted_in_order() {
    let path = fixtures().join("valid/spec/incident-reporting-clock-v1.md");
    let extracted = extracted_document(&path);
    let record = &extracted["extraction"]["records"][0];
    assert_eq!(
        record["reporting_clock_schema"].as_str(),
        Some("reporting-clock/v1")
    );

    let notices = record["notices"].as_array().expect("notice rows");
    assert_eq!(
        notices.len(),
        3,
        "every notice row is retained: {notices:?}"
    );
    assert_eq!(
        notices[0].as_str(),
        Some(
            "E-ISAC and CISA\tauthority\tCIP-008 initial notification\t2026-12-01T10:00Z\t2026-12-01T09:55Z\treport-001"
        )
    );
    assert_eq!(
        notices[1].as_str(),
        Some(
            "E-ISAC and CISA\tauthority\tCIP-008 update\t2026-12-09T09:00Z\t2026-12-09T08:50Z\treport-002"
        )
    );
    assert_eq!(
        notices[2].as_str(),
        Some(
            "E-ISAC and CISA\tauthority\tCIP-008 update\t2026-12-11T10:00Z\t2026-12-11T09:45Z\treport-003"
        )
    );

    let facts = record["reporting_clock"]
        .as_array()
        .expect("reporting clock field rows");
    assert_eq!(facts.len(), 9, "every clock row is retained: {facts:?}");
    assert_eq!(facts[8].as_str(), Some("Determined at\t2026-12-01T09:00Z"));
    assert_eq!(
        facts[7].as_str(),
        Some("New information at\t2026-12-02T09:00Z, 2026-12-04T10:00Z")
    );
    for fact in [
        "Fix available at\tnone",
        "Handled at\tnone",
        "Trust service\tnone",
    ] {
        assert!(
            facts.iter().any(|row| row.as_str() == Some(fact)),
            "the literal none value remains in the extracted facts: {facts:?}"
        );
    }

    let source = fs::read_to_string(path).expect("versioned incident fixture");
    let ambiguous = source
        .replace("| Aware at | 2026-12-01T08:40Z |\n", "")
        .replace(
            "| Regime | cip008-reportable |",
            "| Regime | cip008-reportable |\n| Regime | cip008-attempt |",
        );
    let dir = scratch("reporting-clock-ambiguous-facts");
    let ambiguous_path = dir.join("incident.md");
    fs::write(&ambiguous_path, ambiguous).expect("write ambiguous record");
    let extracted = extracted_document(&ambiguous_path);
    let facts = extracted["extraction"]["records"][0]["reporting_clock"]
        .as_array()
        .expect("extracted reporting clock facts");
    let regimes = facts
        .iter()
        .filter_map(|row| row.as_str()?.split_once('\t'))
        .filter(|(field, _)| *field == "Regime")
        .map(|(_, value)| value)
        .collect::<Vec<_>>();
    assert_eq!(
        regimes,
        ["cip008-reportable", "cip008-attempt"],
        "both duplicate values remain in authored order for the consumer to mark ambiguous: {facts:?}"
    );
    assert!(
        facts.iter().all(|row| row
            .as_str()
            .and_then(|row| row.split_once('\t'))
            .is_none_or(|(field, _)| field != "Aware at")),
        "missing awareness remains missing: {facts:?}"
    );
    let _ = fs::remove_dir_all(&dir);

    let identity = format!("ix://release-answer/sha256:{}", "0f".repeat(32));
    let dir = scratch("reporting-clock-awareness-record");
    let awareness_path = dir.join("incident.md");
    let row = format!("| Aware at | {identity} |");
    fs::write(
        &awareness_path,
        source.replace("| Aware at | 2026-12-01T08:40Z |", &row),
    )
    .expect("write incident that names a saved record");
    let extracted = extracted_document(&awareness_path);
    let facts = extracted["extraction"]["records"][0]["reporting_clock"]
        .as_array()
        .expect("extracted reporting clock facts");
    let named = format!("Aware at\t{identity}");
    assert!(
        facts.iter().any(|row| row.as_str() == Some(named.as_str())),
        "the identity remains unchanged: {facts:?}"
    );
    let _ = fs::remove_dir_all(&dir);

    let missing_applicability = source.replace("| Regime | cip008-reportable |\n", "");
    let dir = scratch("reporting-clock-missing-applicability");
    let missing_applicability_path = dir.join("incident.md");
    fs::write(&missing_applicability_path, missing_applicability)
        .expect("write incident without applicability decision");
    let extracted = extracted_document(&missing_applicability_path);
    let facts = extracted["extraction"]["records"][0]["reporting_clock"]
        .as_array()
        .expect("extracted reporting clock facts");
    assert!(
        facts.iter().all(|row| row
            .as_str()
            .and_then(|row| row.split_once('\t'))
            .is_none_or(|(field, _)| field != "Regime")),
        "missing applicability remains absent for the consumer to report as unresolved: {facts:?}"
    );
    assert!(
        facts
            .iter()
            .any(|row| row.as_str() == Some("Aware at\t2026-12-01T08:40Z")),
        "the awareness fact remains independently present: {facts:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[trace("FR-007-AC-7")]
#[test]
fn obsolete_reporting_clock_schema_fails_with_field_diagnostic() {
    let valid = fixtures().join("valid");
    let invalid = fixtures().join("invalid/incident-obsolete-reporting-clock");
    let dir = scratch("incident-obsolete-reporting-clock");
    copy_tree(&valid, &dir);
    copy_tree(&invalid, &dir);

    let outcome = validate(&dir);
    let findings = corpus_findings(&outcome.lines, &dir);
    let _ = fs::remove_dir_all(&dir);

    assert!(
        !outcome.success,
        "obsolete marker should fail strict validation"
    );
    assert!(
        findings
            .iter()
            .any(|line| line.contains("reporting_clock_schema")),
        "strict validation should name reporting_clock_schema:\n{}",
        findings.join("\n")
    );
}

#[trace("FR-007-AC-1")]
#[test]
fn introductory_prose_before_incident_tables_is_valid() {
    let valid = fixtures().join("valid");
    let dir = scratch("incident-introductory-prose");
    copy_tree(&valid, &dir);
    let incident = dir.join("spec/incident.md");
    let source = fs::read_to_string(&incident).expect("incident fixture");
    let changed = source.replace(
        "## Notices\n\n| Recipient",
        "## Notices\n\nThe `notice_id` records show who was notified.\n\n| Recipient",
    );
    assert_ne!(changed, source, "fixture has a Notices table");
    fs::write(&incident, changed).expect("write introductory prose");
    let outcome = validate(&dir);
    let findings = corpus_findings(&outcome.lines, &dir);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        outcome.success && findings.is_empty(),
        "introductory prose before a valid table should pass:\n{}",
        findings.join("\n")
    );
}

#[trace("FR-007-AC-1")]
#[test]
fn incident_tables_without_outer_pipes_remain_valid() {
    let valid = fixtures().join("valid");
    let dir = scratch("incident-tables-without-outer-pipes");
    copy_tree(&valid, &dir);
    let incident = dir.join("spec/incident.md");
    let source = fs::read_to_string(&incident).expect("incident fixture");
    let (before, sections) = source
        .split_once("\n## Notices\n")
        .expect("fixture has Notices section");
    let sections_without_outer_pipes = sections
        .lines()
        .map(|line| {
            if line.starts_with('|') && line.ends_with('|') {
                line[1..line.len() - 1].trim().to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .replace("---|---|---|---|---", "--- | --- | --- | --- | ---")
        .replace("---|---|---|---", "--- | --- | --- | ---");
    fs::write(
        &incident,
        format!("{before}\n## Notices\n{sections_without_outer_pipes}"),
    )
    .expect("write tables without outer pipes");
    let outcome = validate(&dir);
    let findings = corpus_findings(&outcome.lines, &dir);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        outcome.success && findings.is_empty(),
        "tables without outer pipes should validate:\n{}",
        findings.join("\n")
    );
}

#[trace("FR-007-AC-6")]
#[test]
fn fenced_examples_do_not_satisfy_incident_table_sections() {
    let valid = fixtures().join("valid");
    let source = fs::read_to_string(valid.join("spec/incident.md")).expect("incident fixture");

    for (label, heading, example) in [
        (
            "backtick-fence",
            "Notices",
            "```markdown\n| Recipient | Kind | Due | Sent | Reference |\n|---|---|---|---|---|\n| Example | customer | today | today | Example |\n```",
        ),
        (
            "four-backtick-fence-with-inline-triple",
            "Recovery",
            "````markdown\nAn inline marker ``` appears in this example.\n| Step | Done At | Check | Result |\n|---|---|---|---|\n| Example | today | Example | passed |\n````",
        ),
        (
            "indented-code",
            "Notices",
            "    | Recipient | Kind | Due | Sent | Reference |\n    |---|---|---|---|---|\n    | Example | customer | today | today | Example |",
        ),
        (
            "indented-code-without-outer-pipes",
            "Notices",
            "    Recipient | Kind | Due | Sent | Reference\n    ---|---|---|---|---\n    Example | customer | today | today | Example",
        ),
        (
            "tab-indented-code",
            "Notices",
            "\tRecipient | Kind | Due | Sent | Reference\n\t---|---|---|---|---\n\tExample | customer | today | today | Example",
        ),
    ] {
        let dir = scratch(&format!("incident-example-{label}"));
        copy_tree(&valid, &dir);
        let incident = dir.join("spec/incident.md");
        let changed = source
            .split_once("\n## Notices\n")
            .map(|(prefix, _)| format!("{prefix}\n## {heading}\n\n{example}\n"))
            .expect("fixture has Notices section");
        fs::write(&incident, changed).expect("write non-table example");
        let outcome = validate(&dir);
        let findings = corpus_findings(&outcome.lines, &dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(
            !outcome.success && !findings.is_empty(),
            "{label} example in {heading} should be refused:\n{}",
            findings.join("\n")
        );
    }
}

#[trace("FR-014-AC-1")]
#[test]
fn a_cutover_plan_extracts_its_way_back() {
    let full = &record("spec/cutover_plan.md")["record"];
    assert_eq!(full["planned_date"], "2026-03-21");
    assert_eq!(
        full["way_back_steps"][1],
        json!({ "order": "2", "step": "Replay the new postings into the old ledger" })
    );
    assert_eq!(
        full["point_of_no_return"],
        "The first month-end close on the new ledger"
    );
    let short = &record("spec/cutover_plan-required-only.md")["record"];
    for key in ["planned_date", "switch_steps"] {
        assert!(short.get(key).is_none(), "{short}");
    }
    assert_eq!(
        short["return_point"],
        "Old ledger snapshot taken when postings stop"
    );
}

#[trace("FR-014-AC-5")]
#[test]
fn a_cutover_plan_holds_nothing_that_was_done() {
    let dir = scratch("cutover-plan-other-sections");
    copy_tree(&fixtures().join("valid"), &dir);
    let path = dir.join("spec/cutover_plan.md");
    let mut text = fs::read_to_string(&path).expect("plan fixture");
    for (heading, value) in [
        ("Approver", "Head of Finance Operations"),
        ("Decision", "go"),
        ("Mode", "executed"),
        ("Proof", "Balance comparison"),
    ] {
        text.push_str(&format!("\n## {heading}\n\n`{value}`\n"));
    }
    fs::write(&path, text).expect("write plan");
    let outcome = validate(&dir);
    let findings = corpus_findings(&outcome.lines, &dir);
    let semantic = extract_semantic(&dir, "spec/cutover_plan.md");
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(findings, [""; 0]);
    for key in ["approver", "decision", "mode", "proof"] {
        assert!(semantic["record"].get(key).is_none(), "{semantic}");
    }
}

#[trace("FR-007-AC-4")]
#[test]
fn incident_can_reference_a_vulnerability() {
    let dir = scratch("incident-vulnerability-reference");
    let path = dir.join("spec/incident.md");
    copy_tree(&fixtures().join("valid"), &dir);
    let source =
        fs::read_to_string(fixtures().join("valid/spec/incident.md")).expect("incident fixture");
    let changed = source.replacen(
        "object: incident\n",
        "object: incident\nrelationships:\n  - type: references\n    target: VUL-001\n",
        1,
    );
    assert_ne!(changed, source);
    fs::write(&path, changed).expect("write incident with vulnerability link");
    fs::write(
        dir.join("spec/vulnerability.md"),
        "---\nid: VUL-001\ntitle: UnrotatedRefreshToken\ntype: vulnerability\nobject: vulnerability\n---\n# [VUL-001] UnrotatedRefreshToken\n",
    )
    .expect("write vulnerability target artifact");
    let module_args = vulnerability_test_module_args();
    let mut command = Command::new(quire());
    command
        .args(["validate", "--okf", "--strict"])
        .args(&module_args);
    for (repo, member) in members() {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", dir.join(member).display()));
    }
    let validated = command.output().expect("validate vulnerability reference");
    assert!(
        validated.status.success(),
        "incident and typed vulnerability should validate:\n{}",
        String::from_utf8_lossy(&validated.stderr)
    );
    let extracted = extracted_document(&path);

    let edges = extracted["edges"].as_array().expect("edges");
    assert!(
        edges
            .iter()
            .any(|edge| { edge["type"] == "references" && edge["target"] == "VUL-001" }),
        "expected one references edge to VUL-001, got {edges:?}"
    );
    let original_manifest =
        fs::read_to_string(root().join("spec_objects_operational/manifest.yaml"))
            .expect("operational manifest");
    let denied_module = scratch("incident-vulnerability-reference-disallowed");
    copy_tree(&root().join("spec_objects_operational"), &denied_module);
    let changed_manifest = original_manifest.replacen(
        "    references: [deployment, hazard, soup_record, vulnerability, assessable]",
        "    references: [deployment, hazard, soup_record, assessable]",
        1,
    );
    assert_ne!(
        changed_manifest, original_manifest,
        "incident allowed_links entry"
    );
    fs::write(denied_module.join("manifest.yaml"), changed_manifest)
        .expect("write negative-control module");
    let mut denied = Command::new(quire());
    let mut denied_module_args = module_args;
    let operational_path = root()
        .join("spec_objects_operational")
        .display()
        .to_string();
    let own_module_arg = denied_module_args
        .iter_mut()
        .rev()
        .find(|argument| **argument == operational_path)
        .expect("module args end with operational module");
    *own_module_arg = denied_module.display().to_string();
    denied
        .args(["validate", "--okf", "--strict"])
        .args(denied_module_args);
    for (repo, member) in members() {
        denied
            .arg("--repo")
            .arg(format!("{repo}={}", dir.join(member).display()));
    }
    let rejected = denied.output().expect("validate disallowed relationship");
    assert!(
        !rejected.status.success(),
        "validation should reject a link when vulnerability is removed from allowed_links"
    );
    let _ = fs::remove_dir_all(&denied_module);
    let _ = fs::remove_dir_all(&dir);
}

/// The availability state of one kind of declaration in a complete document.
fn expected_state(object_type: &str, kind: &str) -> &'static str {
    let available = match kind {
        "fields" => !matches!(
            object_type,
            "alert"
                | "runbook"
                | "maintenance_plan"
                | "stage_gate"
                | "cutover_plan"
                | "cutover"
                | "rollback"
                | "retirement"
        ),
        "operations" => matches!(object_type, "runbook" | "deployment" | "maintenance_plan"),
        _ => true,
    };
    if available {
        "available"
    } else {
        "not_applicable"
    }
}

/// Implements: FR-005-AC-4.
#[test]
fn availability_states_match_each_type() {
    for (document, object_type) in DECLARATIONS {
        if document.contains("-without-") || document.contains("-required-only") {
            continue;
        }
        let availability = &record(document)["availability"];
        for kind in ["fields", "clauses", "operations"] {
            assert_eq!(
                availability[kind]["state"],
                expected_state(object_type, kind),
                "{document}: {kind}"
            );
        }
    }
}

/// Implements: FR-006-AC-1, FR-006-AC-2.
#[test]
fn a_document_without_an_optional_section_omits_its_key() {
    for (document, key) in [
        ("spec/configuration-without-properties.md", "fields"),
        ("spec/sli-without-properties.md", "fields"),
        ("spec/incident-without-properties.md", "fields"),
        ("spec/migration-without-invariants.md", "clauses"),
        ("spec/slo-without-invariants.md", "clauses"),
        ("spec/alert-without-invariants.md", "clauses"),
        ("spec/runbook-without-operations.md", "operations"),
        ("spec/deployment-without-operations.md", "operations"),
    ] {
        let semantic = record(document);
        assert!(semantic.get(key).is_none(), "{document}: {key} present");
        assert_eq!(
            semantic["availability"][key]["state"], "not_applicable",
            "{document}"
        );
    }
}

/// Implements: FR-005-AC-2, FR-005-CON-2.
#[test]
fn table_and_sysml_forms_extract_identical_fields() {
    for (table, fence) in [
        ("spec/configuration.md", "spec/configuration-sysml.md"),
        ("spec/sli.md", "spec/sli-sysml.md"),
        ("spec/deployment.md", "spec/deployment-sysml.md"),
    ] {
        let table = record(table);
        let fence = record(fence);
        assert_eq!(table["fieldsForm"], "table");
        assert_eq!(fence["fieldsForm"], "fence");
        assert_eq!(table["fields"], fence["fields"]);
    }
}

/// Implements: FR-005-AC-9, FR-004-AC-4, FR-004-AC-5, FR-004-AC-8, FR-004-AC-14.
#[test]
fn measurement_and_occurrence_rows_are_extracted() {
    for document in ["spec/sli.md", "spec/slo.md"] {
        let semantic = record(document);
        assert!(
            fields(&semantic)
                .iter()
                .any(|f| f["type"]["unit"].is_string()),
            "{document}: no field carries a unit"
        );
    }
    let incident = record("spec/incident.md");
    assert!(fields(&incident).iter().any(|f| f["identity"] == true));
    assert!(
        fields(&incident)
            .iter()
            .filter(|f| targets_timestamp(f))
            .count()
            > 1
    );
    for document in [
        "spec/configuration.md",
        "spec/migration.md",
        "spec/sli.md",
        "spec/slo.md",
        "spec/deployment.md",
    ] {
        assert!(
            !fields(&record(document)).iter().any(targets_timestamp),
            "{document}: a standing definition declares an occurrence row"
        );
    }
}

/// Implements: FR-004-AC-5.
#[test]
fn the_slo_kernel_frontmatter_pair_rides_beside_the_typed_record() {
    assert_eq!(
        record("spec/slo.md")["record"],
        json!({ "target": "99.9%", "window": "30d" })
    );
}

#[trace("FR-008-AC-1", "FR-008-AC-4", "FR-008-AC-8")]
#[test]
fn move_and_retirement_records_extract_their_values() {
    let closed = record("spec/stage_gate.md");
    assert_eq!(closed["record"]["stage_status"], "closed");
    assert_eq!(
        closed["record"]["gate_evidence"],
        json!([{ "reference": "Reconciliation report LGR-R10", "date": "2026-03-13" }])
    );
    let open = record("spec/stage_gate-open.md");
    assert_eq!(open["record"]["stage_status"], "open");
    assert!(open["record"].get("gate_evidence").is_none(), "{open}");
    assert_eq!(
        closed["record"]["left_in_place"],
        json!([
            { "part": "New ledger for the pilot accounts", "runs": "yes",
              "usable_alone": "yes" },
            { "part": "Nightly copy back to the old ledger", "runs": "yes",
              "usable_alone": "no", "unfinished": "Copies balances only, no postings" }
        ])
    );
    assert!(open["record"].get("left_in_place").is_none(), "{open}");
    assert_eq!(
        record("spec/cutover.md")["record"]["rollback_point"],
        "Old ledger snapshot LGR-SNAP-0321, taken at 2026-03-21 01:00 UTC"
    );
    assert_eq!(record("spec/rollback.md")["record"]["mode"], "rehearsal");
    assert_eq!(
        record("spec/retirement.md")["record"]["readers"][1],
        json!({ "reader": "Audit export", "confirmed_gone": "2026-06-16" })
    );
}
