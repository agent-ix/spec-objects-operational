//! The recovery records (FR-011): what a recovery target, backup and drill must
//! state, and what is reported about a critical system.
//!
//! The corpus is `tests/fixtures/recovery`. The governance types its records
//! link to come from the stand-in module `support` loads. Each case changes one thing
//! in a copy of the corpus.

mod support;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use support::{copy_tree, corpus_findings, fixtures, module_args, quire, root, scratch};

fn corpus() -> PathBuf {
    fixtures().join("recovery")
}

struct Run {
    success: bool,
    findings: Vec<String>,
}

fn validate(dir: &Path) -> Run {
    let output = Command::new(quire())
        .args(["validate", "--okf", "--strict"])
        .args(module_args())
        .arg("--repo")
        .arg(format!("example-org/example-kb={}", dir.display()))
        .output()
        .expect("run quire validate; run `make modules`");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    Run {
        success: output.status.success(),
        findings: corpus_findings(&lines, dir),
    }
}

/// Validate a copy of the corpus after `change` has edited it.
fn changed(label: &str, change: impl FnOnce(&Path)) -> Run {
    // Tests run together and reuse labels, so each copy has its own number.
    static COPIES: AtomicUsize = AtomicUsize::new(0);
    let copy = COPIES.fetch_add(1, Ordering::Relaxed);
    let dir = scratch(&format!("recovery-{label}-{copy}"));
    copy_tree(&corpus(), &dir);
    change(&dir.join("spec"));
    let run = validate(&dir);
    let _ = fs::remove_dir_all(&dir);
    run
}

/// Replace `from`, which must be present, so that no case passes unchanged.
fn replace(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).expect("fixture");
    assert!(text.contains(from), "{}: no {from:?}", path.display());
    fs::write(path, text.replacen(from, to, 1)).expect("write fixture");
}

/// Each `(label, document, from, to)` edit is refused, naming the document.
fn assert_each_refused(cases: &[(&str, &str, &str, &str)]) {
    let mut accepted = Vec::new();
    for (label, document, from, to) in cases {
        let run = changed(label, |spec| replace(&spec.join(document), from, to));
        let named = run.findings.iter().any(|line| line.contains(document));
        if run.success || !named {
            accepted.push(format!("{label}: {}", run.findings.join("\n  ")));
        }
    }
    assert!(accepted.is_empty(), "not refused:\n{}", accepted.join("\n"));
}

/// Each `(label, document, from, to)` edit leaves the corpus clean.
fn assert_each_accepted(cases: &[(&str, &str, &str, &str)]) {
    let mut refused = Vec::new();
    for (label, document, from, to) in cases {
        let run = changed(label, |spec| replace(&spec.join(document), from, to));
        if !run.success || !run.findings.is_empty() {
            refused.push(format!("{label}: {}", run.findings.join("\n  ")));
        }
    }
    assert!(refused.is_empty(), "refused:\n{}", refused.join("\n"));
}

#[trace("FR-011-AC-1")]
#[test]
fn the_recovery_corpus_passes_strict_validation_with_no_finding() {
    let run = validate(&corpus());
    assert!(
        run.success && run.findings.is_empty(),
        "{}",
        run.findings.join("\n")
    );
}

#[trace("FR-013-AC-1")]
#[test]
fn shipped_recovery_templates_validate_with_their_synthetic_links() {
    let copied = scratch("recovery-template-corpus");
    copy_tree(&corpus(), &copied);
    for name in [
        "recovery_plan.md",
        "recovery_plan_continuity.md",
        "recovery_draft.md",
        "outage_cost.md",
        "incident_plan.md",
        "incident_exercise.md",
    ] {
        fs::copy(
            root().join("spec_objects_operational/templates").join(name),
            copied.join("spec").join(name),
        )
        .expect("copy shipped recovery template into the full corpus");
    }
    let run = validate(&copied);
    let _ = fs::remove_dir_all(&copied);
    assert!(
        run.success && run.findings.is_empty(),
        "{}",
        run.findings.join("\n")
    );
}

fn record(document: &str) -> Value {
    let corpus = corpus();
    let output = Command::new(quire())
        .args(["--diagnostics-format", "json", "extract"])
        .arg(corpus.join("spec").join(document))
        .arg("--semantic")
        .args(module_args())
        .arg("--repo")
        .arg(format!("example-org/example-kb={}", corpus.display()))
        .output()
        .expect("run quire extract");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let parsed: Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(parsed["semantic"]["diagnostics"], json!([]), "{document}");
    parsed["semantic"]["record"].clone()
}

#[trace("FR-011-AC-1")]
#[test]
fn the_values_the_checks_compare_are_extracted_typed() {
    let target = record("target.md");
    assert_eq!(target["max_downtime_minutes"], 240);
    assert_eq!(target["max_data_loss_minutes"], 15);
    assert_eq!(target["test_interval_days"], 36500);

    let backup = record("backup.md");
    assert_eq!(backup["check_result"], "passed");
    assert_eq!(backup["key_held_at"], "Operations safe, sealed envelope 4");

    let drill = record("drill.md");
    assert_eq!(drill["ended"], "2026-12-01T04:30:00Z");
    assert_eq!(drill["measured_downtime_minutes"], 150);
    assert_eq!(drill["validity_interval"]["end"], "2125-01-01");
    assert_eq!(
        drill["steps"][2],
        json!({ "step": "Check order totals", "result": "passed",
                "finished_at": "2026-12-01T04:30:00Z" })
    );

    assert_eq!(
        record("runbook.md")["restore_order"],
        json!([{ "order": "1", "system": "AST-001" }, { "order": "2", "system": "AST-002" }])
    );
}

#[trace("FR-011-AC-10")]
#[test]
fn restored_release_commit_is_optional_and_preserved() {
    let drill = record("drill.md");
    assert_eq!(
        drill["restored_release_commit"],
        "0123456789abcdef0123456789abcdef01234567"
    );

    assert_each_accepted(&[
        (
            "no-restored-release-commit",
            "drill.md",
            "restored_release_commit: \"0123456789abcdef0123456789abcdef01234567\"\n",
            "",
        ),
        (
            "sha256-restored-release-commit",
            "drill.md",
            "0123456789abcdef0123456789abcdef01234567",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        ),
    ]);
    assert_each_refused(&[
        (
            "blank-restored-release-commit",
            "drill.md",
            "restored_release_commit: \"0123456789abcdef0123456789abcdef01234567\"\n",
            "restored_release_commit: \" \"\n",
        ),
        (
            "short-restored-release-commit",
            "drill.md",
            "restored_release_commit: \"0123456789abcdef0123456789abcdef01234567\"\n",
            "restored_release_commit: \"0123456789abcdef0\"\n",
        ),
        (
            "non-commit-restored-release-commit",
            "drill.md",
            "restored_release_commit: \"0123456789abcdef0123456789abcdef01234567\"\n",
            "restored_release_commit: \"latest\"\n",
        ),
    ]);
}

#[trace("FR-013-AC-1")]
#[test]
fn recovery_plan_and_outage_cost_extract_their_contract_fields() {
    let plan = record("recovery_plan.md");
    assert_eq!(plan["plan_form"], "recovery_plan");
    assert_eq!(plan["version"], "1.0");
    assert_eq!(
        plan["recovery_steps"][0],
        json!({
            "order": "1",
            "system": "ix://example-org/example-kb/AST-001",
            "owner": "ix://example-org/example-kb/PRN-001",
            "stand_in": "ix://example-org/example-kb/POS-001",
            "expected_minutes": "45",
            "check": "Confirm the service health check passes."
        })
    );
    assert_eq!(
        plan["recovery_authorization"][0]["start_condition"],
        "Start after the incident lead declares the service unavailable."
    );
    assert_eq!(
        plan["approval"][0],
        json!({
            "approved_by": "ix://example-org/example-kb/PRN-001",
            "approved_version": "1.0",
            "approved_at": "2026-12-26T12:00:00Z"
        })
    );

    let cost = record("outage_cost.md");
    assert_eq!(cost["assessed_on"], "2026-12-26");
    assert_eq!(cost["impacts"].as_array().unwrap().len(), 4);
    assert_eq!(cost["impacts"][0]["horizon"], "one_hour");
    assert_eq!(cost["impacts"][3]["horizon"], "one_week");
    assert_eq!(cost["impacts"][0]["amount"], "1200.00");
    assert_eq!(cost["impacts"][0]["currency"], "USD");
}

#[trace("FR-013-AC-6")]
#[test]
fn an_incomplete_recovery_draft_validates_values_without_plan_links() {
    let draft = record("recovery_draft.md");
    assert_eq!(draft["plan_form"], "recovery_draft");
    assert_eq!(draft["recovery_steps"][0]["expected_minutes"], "45");
    assert_eq!(
        draft["recovery_authorization"][0]["start_condition"],
        "Start after the incident lead declares the service unavailable."
    );

    assert_each_refused(&[
        (
            "recovery-draft-marker-required",
            "recovery_draft.md",
            "plan_form: recovery_draft\n",
            "",
        ),
        (
            "recovery-draft-invalid-supplied-minutes",
            "recovery_draft.md",
            "| 45 | Confirm the service health check passes. |",
            "| 0 | Confirm the service health check passes. |",
        ),
        (
            "recovery-draft-cannot-claim-approval",
            "recovery_draft.md",
            "## Steps\n",
            "## Approval\n\n| Approved By | Approved Version | Approved At |\n|---|---|---|\n| ix://example-org/example-kb/PRN-001 | draft-1 | 2026-12-26T12:00:00Z |\n\n## Steps\n",
        ),
    ]);
}

#[trace("FR-013-AC-6")]
#[test]
fn a_complete_recovery_plan_still_requires_every_link() {
    assert_each_refused(&[
        (
            "complete-plan-missing-target-link",
            "recovery_plan.md",
            "  - {type: plans_for, target: \"ix://example-org/example-kb/RTG-001\"}\n",
            "",
        ),
        (
            "complete-plan-missing-step-system-link",
            "recovery_plan.md",
            "  - {type: recovery_step_for, target: \"ix://example-org/example-kb/AST-001\"}\n",
            "",
        ),
        (
            "complete-plan-missing-owner-link",
            "recovery_plan.md",
            "  - {type: step_owned_by, target: \"ix://example-org/example-kb/PRN-001\"}\n",
            "",
        ),
        (
            "complete-plan-missing-stand-in-link",
            "recovery_plan.md",
            "  - {type: step_stand_in_by, target: \"ix://example-org/example-kb/POS-001\"}\n",
            "",
        ),
        (
            "complete-plan-missing-start-authority",
            "recovery_plan.md",
            "  - {type: authorized_to_start, target: \"ix://example-org/example-kb/PRN-001\"}\n",
            "",
        ),
    ]);
}

const CONTINUITY: [&str; 5] = [
    "manual_workarounds",
    "workaround_steps",
    "work_sites",
    "minimum_staff",
    "contacts",
];

/// The text of `document` from `## <heading>` up to the next section.
fn section(document: &str, heading: &str) -> String {
    let text = fs::read_to_string(corpus().join("spec").join(document)).expect("fixture");
    let start = text.find(&format!("## {heading}\n")).expect("section");
    let end = text[start + 3..]
        .find("\n## ")
        .map_or(text.len(), |end| start + 3 + end + 1);
    text[start..end].to_string()
}

#[trace("FR-017-AC-1")]
#[test]
fn a_plan_states_how_a_process_goes_on_by_hand() {
    let plan = record("continuity_plan.md");
    let process = "ix://example-org/example-kb/PROC-001";
    let role = "ix://example-org/example-kb/POS-001";
    assert_eq!(
        plan["manual_workarounds"],
        json!([{
            "process": process, "workaround": "Take orders on paper forms",
            "lasts_minutes": "480", "last_tried": "2026-11-12", "result": "passed"
        }])
    );
    assert_eq!(
        plan["workaround_steps"][1],
        json!({
            "process": process, "order": "2", "role": role,
            "step": "Enter the forms once the system is back."
        })
    );
    assert_eq!(
        plan["work_sites"],
        json!([{
            "process": process, "if_closed": "Main office",
            "work_from": "The warehouse office"
        }])
    );
    assert_eq!(
        plan["minimum_staff"],
        json!([{ "process": process, "role": role, "people": "2" }])
    );
    assert_eq!(
        plan["contacts"][1],
        json!({
            "process": process, "contact": "Carrier",
            "reason": "Is told that labels are written by hand",
            "list_kept_at": "ix://example-org/example-kb/AST-001"
        })
    );
}

#[trace("FR-017-AC-2")]
#[test]
fn runbooks_plans_and_drafts_without_continuity_parts_stay_as_they_were() {
    for document in ["runbook.md", "recovery_plan.md", "recovery_draft.md"] {
        let found = record(document);
        for key in CONTINUITY {
            assert!(found.get(key).is_none(), "{document}: {key}");
        }
    }
}

#[trace("FR-017-AC-3")]
#[test]
fn each_continuity_part_stands_alone_but_a_workaround_needs_its_steps() {
    let doc = "continuity_plan.md";
    let headings = [
        "Manual Workarounds",
        "Workaround Steps",
        "Work Sites",
        "Minimum Staff",
        "Contacts",
    ];
    let parts = headings.map(|heading| section(doc, heading));
    for (index, heading) in headings.iter().enumerate() {
        let run = changed("one-part", |spec| {
            for (other, part) in parts.iter().enumerate() {
                if other != index {
                    replace(&spec.join(doc), part, "");
                }
            }
        });
        let alone = index > 1;
        assert_eq!(run.success, alone, "{heading}: {}", run.findings.join("\n"));
        assert_eq!(run.findings.is_empty(), alone, "{heading}");
    }
}

#[trace("FR-017-AC-4")]
#[test]
fn a_continuity_value_that_says_nothing_is_refused() {
    let doc = "continuity_plan.md";
    let process = "ix://example-org/example-kb/PROC-001";
    let tried = "| 480 | 2026-11-12 | passed |";
    let refused: Vec<(&str, String, String)> = [
        ("no-duration", "| 0 | 2026-11-12 | passed |"),
        ("part-duration", "| 1.5 | 2026-11-12 | passed |"),
        ("text-duration", "| a day | 2026-11-12 | passed |"),
        ("tried-not-tried", "| 480 | 2026-11-12 | not-tried |"),
        ("never-passed", "| 480 | never | passed |"),
        ("unknown-result", "| 480 | 2026-11-12 | fine |"),
        ("month-13", "| 480 | 2026-13-12 | passed |"),
        ("empty-date", "| 480 | | passed |"),
    ]
    .map(|(label, to)| (label, tried.to_string(), to.to_string()))
    .into_iter()
    .chain([
        (
            "nobody",
            "POS-001 | 2 |".to_string(),
            "POS-001 | 0 |".to_string(),
        ),
        (
            "role-by-name",
            "| ix://example-org/example-kb/POS-001 | 2 |".to_string(),
            "| The order clerk | 2 |".to_string(),
        ),
        (
            "process-by-name",
            format!("| {process} | Main office |"),
            "| Orders | Main office |".to_string(),
        ),
        (
            "no-list",
            "| Printed list in the warehouse office |".to_string(),
            "| |".to_string(),
        ),
        (
            "no-step",
            "| 1 | Hand out the numbered paper forms. |".to_string(),
            "| 1 | |".to_string(),
        ),
    ])
    .collect();
    let cases: Vec<(&str, &str, &str, &str)> = refused
        .iter()
        .map(|(label, from, to)| (*label, doc, from.as_str(), to.as_str()))
        .collect();
    assert_each_refused(&cases);
    assert_each_accepted(&[
        ("never-tried", doc, tried, "| 480 | never | not-tried |"),
        (
            "tried-and-failed",
            doc,
            tried,
            "| 480 | 2026-11-12 | failed |",
        ),
    ]);
}

#[trace("FR-017-AC-5")]
#[test]
fn an_ordinary_runbook_has_no_continuity_parts() {
    let contacts = section("continuity_plan.md", "Contacts");
    let run = changed("ordinary-runbook-contacts", |spec| {
        let runbook = spec.join("runbook.md");
        let text = fs::read_to_string(&runbook).expect("runbook");
        fs::write(&runbook, format!("{text}\n{contacts}")).expect("runbook");
    });
    assert!(
        !run.success && run.findings.iter().any(|line| line.contains("runbook.md")),
        "{}",
        run.findings.join("\n")
    );
}

#[trace("FR-017-AC-6")]
#[test]
fn a_plan_continues_processes_only() {
    assert_each_refused(&[(
        "continues-a-system",
        "continuity_plan.md",
        "{type: continues, target: \"ix://example-org/example-kb/PROC-001\"}",
        "{type: continues, target: \"ix://example-org/example-kb/AST-001\"}",
    )]);
}

#[trace("FR-018-AC-1")]
#[test]
fn an_incident_plan_and_its_exercise_extract_their_rows() {
    let plan = record("incident_plan.md");
    let (person, role) = (
        "ix://example-org/example-kb/PRN-001",
        "ix://example-org/example-kb/POS-001",
    );
    assert_eq!(plan["version"], "1.0");
    assert_eq!(
        plan["duties"][0],
        json!({"duty": "declare", "role": role, "stand_in": person})
    );
    assert_eq!(plan["duties"].as_array().map(Vec::len), Some(4));
    assert_eq!(
        plan["reporting_regimes"],
        json!([{
            "regime": "nis2-significant-incident",
            "applies_because": "The example organization runs an essential service."
        }])
    );
    let exercise = record("incident_exercise.md");
    assert_eq!(exercise["result"], "failed");
    assert_eq!(exercise["steps"][2]["result"], "failed");
    assert_eq!(
        exercise["corrective_actions"][0]["reference"],
        json!("TASK-31")
    );
    assert!(
        exercise["scenario"]
            .as_str()
            .is_some_and(|text| text.starts_with("The example system stops"))
    );
}

#[trace("FR-018-AC-2")]
#[test]
fn an_incident_plan_says_who_for_which_system_and_no_deadline() {
    let doc = "incident_plan.md";
    assert_each_refused(&[
        (
            "plan-for-no-system",
            doc,
            "  - {type: responds_for, target: \"ix://example-org/example-kb/AST-001\"}\n",
            "",
        ),
        (
            "plan-without-hand-over",
            doc,
            "  - {type: hands_over_to, target: \"ix://example-org/example-kb/RUN-REC-001\"}\n",
            "",
        ),
        ("unknown-duty", doc, "| declare |", "| shout |"),
        (
            "role-by-name",
            doc,
            "| declare | ix://example-org/example-kb/POS-001 |",
            "| declare | the clerk |",
        ),
        (
            "stand-in-by-name",
            doc,
            "| ix://example-org/example-kb/PRN-001 |\n| decide",
            "| somebody |\n| decide",
        ),
        (
            "deadline-typed-again",
            doc,
            "| Regime | Applies Because |\n|---|---|\n| nis2-significant-incident |",
            "| Regime | Due | Applies Because |\n|---|---|---|\n| nis2-significant-incident | 24 hours |",
        ),
    ]);
    assert_each_accepted(&[
        (
            "nobody-stands-in",
            doc,
            "| ix://example-org/example-kb/PRN-001 |\n| decide",
            "| none |\n| decide",
        ),
        ("no-regime", doc, &section(doc, "Reporting Regimes"), ""),
    ]);
}

#[trace("FR-018-AC-3")]
#[test]
fn an_exercise_cannot_read_as_passed_while_a_step_failed() {
    let doc = "incident_exercise.md";
    assert_each_refused(&[
        (
            "passed-with-a-failed-step",
            doc,
            "result: failed",
            "result: passed",
        ),
        (
            "failed-without-an-action",
            doc,
            &section(doc, "Corrective Actions"),
            "",
        ),
        (
            "ends-before-it-starts",
            doc,
            "ended: 2026-12-03T10:30:00Z",
            "ended: 2026-12-03T08:30:00Z",
        ),
        (
            "nobody-took-part",
            doc,
            "  - {type: took_part, target: \"ix://example-org/example-kb/PRN-001\"}\n  - {type: took_part, target: \"ix://example-org/example-kb/POS-001\"}\n",
            "",
        ),
        (
            "no-scenario",
            doc,
            "scenario: \"The example system stops at nine on a working day, and a customer reports it first\"
",
            "",
        ),
    ]);
    let passed = changed("every-step-passed", |spec| {
        let exercise = spec.join(doc);
        replace(&exercise, "result: failed", "result: passed");
        replace(&exercise, "| failed |", "| passed |");
        replace(&exercise, &section(doc, "Corrective Actions"), "");
    });
    assert!(
        passed.success && passed.findings.is_empty(),
        "{}",
        passed.findings.join("\n")
    );
}

#[trace("FR-019-AC-1", "FR-019-AC-2")]
#[test]
fn a_plan_says_where_its_copies_and_the_backup_key_are() {
    let copy = |copy: &str, kept: &str| json!({ "copy": copy, "kept_at": kept });
    assert_eq!(
        record("recovery_plan.md")["plan_copies"],
        json!([
            copy("Printed", "The safe in the main office"),
            copy("File", "ix://example-org/example-kb/AST-001"),
        ])
    );
    assert!(record("runbook.md").get("plan_copies").is_none());
    let doc = "recovery_plan.md";
    assert_each_accepted(&[
        ("no-copies", doc, &section(doc, "Plan Copies"), ""),
        (
            "key-on-a-system",
            "backup.md",
            &section("backup.md", "Key Held At"),
            "## Key Held At\n\n`ix://example-org/example-kb/AST-002`\n",
        ),
    ]);
    assert_each_refused(&[
        (
            "copy-nowhere",
            doc,
            "| Printed | The safe in the main office |",
            "| Printed | |",
        ),
        (
            "copies-without-place",
            doc,
            "| Copy | Kept At |",
            "| Copy | Note |",
        ),
    ]);
    let copies = section(doc, "Plan Copies");
    let ordinary = changed("ordinary-runbook-copies", |spec| {
        let runbook = spec.join("runbook.md");
        let text = fs::read_to_string(&runbook).expect("runbook");
        fs::write(&runbook, format!("{text}\n{copies}")).expect("runbook");
    });
    assert!(!ordinary.success, "only a plan has copies");
}

#[trace("FR-013-AC-2")]
#[test]
fn the_legacy_runbook_without_recovery_plan_fields_still_extracts() {
    let runbook = record("runbook.md");
    assert_eq!(runbook["restore_order"][0]["system"], "AST-001");
    assert!(runbook.get("recovery_steps").is_none());
    assert!(runbook.get("approval").is_none());
}

#[trace("FR-013-AC-2")]
#[test]
fn legacy_runbook_relationship_metadata_stays_open() {
    assert_each_accepted(&[(
        "legacy-runbook-relationship-metadata",
        "runbook.md",
        "object: runbook\n---",
        "object: runbook\nrelationships:\n  - {type: references, target: \"ix://example-org/example-kb/DEP-001\", description: Existing link metadata, rationale: Keep legacy shape, cardinality: 0..1}\n---",
    )]);
}

#[trace("FR-013-AC-3")]
#[test]
fn required_outage_horizons_and_relationships_and_amount_pairs_are_enforced() {
    assert_each_refused(&[
        (
            "outage-cost-missing-horizon",
            "outage_cost.md",
            "| one_week |",
            "| one_day |",
        ),
        (
            "outage-cost-only-amount",
            "outage_cost.md",
            "1200.00 | USD",
            "1200.00 | ",
        ),
        (
            "outage-cost-only-currency",
            "outage_cost.md",
            "1200.00 | USD",
            " | USD",
        ),
        (
            "outage-cost-duplicate-system",
            "outage_cost.md",
            "  - {type: assesses_outage_for, target: \"ix://example-org/example-kb/AST-001\"}\n",
            "  - {type: assesses_outage_for, target: \"ix://example-org/example-kb/AST-001\"}\n  - {type: assesses_outage_for, target: \"ix://example-org/example-kb/AST-001\"}\n",
        ),
        (
            "outage-cost-duplicate-assessor",
            "outage_cost.md",
            "  - {type: assessed_by, target: \"ix://example-org/example-kb/PRN-001\"}\n",
            "  - {type: assessed_by, target: \"ix://example-org/example-kb/PRN-001\"}\n  - {type: assessed_by, target: \"ix://example-org/example-kb/PRN-001\"}\n",
        ),
        (
            "recovery-plan-requires-graph-links",
            "recovery_plan.md",
            "relationships:\n  - {type: plans_for, target: \"ix://example-org/example-kb/RTG-001\"}\n  - {type: recovery_step_for, target: \"ix://example-org/example-kb/AST-001\"}\n  - {type: step_owned_by, target: \"ix://example-org/example-kb/PRN-001\"}\n  - {type: step_stand_in_by, target: \"ix://example-org/example-kb/POS-001\"}\n  - {type: authorized_to_start, target: \"ix://example-org/example-kb/PRN-001\"}\n  - {type: approved_by, target: \"ix://example-org/example-kb/PRN-001\"}\n",
            "",
        ),
        (
            "recovery-plan-marker-required",
            "recovery_plan.md",
            "plan_form: recovery_plan\n",
            "",
        ),
        (
            "recovery-plan-missing-target-link",
            "recovery_plan.md",
            "  - {type: plans_for, target: \"ix://example-org/example-kb/RTG-001\"}\n",
            "",
        ),
        (
            "recovery-plan-missing-system-link",
            "recovery_plan.md",
            "  - {type: recovery_step_for, target: \"ix://example-org/example-kb/AST-001\"}\n",
            "",
        ),
        (
            "recovery-plan-missing-owner-link",
            "recovery_plan.md",
            "  - {type: step_owned_by, target: \"ix://example-org/example-kb/PRN-001\"}\n",
            "",
        ),
        (
            "recovery-plan-missing-stand-in-link",
            "recovery_plan.md",
            "  - {type: step_stand_in_by, target: \"ix://example-org/example-kb/POS-001\"}\n",
            "",
        ),
        (
            "recovery-plan-missing-start-authority",
            "recovery_plan.md",
            "  - {type: authorized_to_start, target: \"ix://example-org/example-kb/PRN-001\"}\n",
            "",
        ),
    ]);
}

#[trace("FR-011-AC-2")]
#[test]
fn a_recovery_target_missing_a_value_or_link_is_refused() {
    let system = "  - {type: target_for, target: \"ix://example-org/example-kb/AST-001\"}\n";
    let two = "  - {type: target_for, target: \"ix://example-org/example-kb/AST-001\"}\n  - {type: target_for, target: \"ix://example-org/example-kb/AST-002\"}\n";
    let set_by = "  - {type: set_by, target: \"ix://example-org/example-kb/PRN-001\"}\n";
    let doc = "target.md";
    assert_each_refused(&[
        ("no-downtime", doc, "max_downtime_minutes: 240\n", ""),
        ("no-data-loss", doc, "max_data_loss_minutes: 15\n", ""),
        ("no-interval", doc, "test_interval_days: 36500\n", ""),
        ("negative", doc, "minutes: 240", "minutes: -1"),
        ("fraction", doc, "minutes: 240", "minutes: 1.5"),
        ("text", doc, "minutes: 240", "minutes: \"4h\""),
        ("zero-interval", doc, "days: 36500", "days: 0"),
        ("no-system", doc, system, ""),
        ("two-systems", doc, system, two),
        ("no-set-by", doc, set_by, ""),
        (
            "wrong-kind",
            doc,
            "example-kb/AST-001",
            "example-kb/RUN-001",
        ),
    ]);
    // One day is a valid interval; the drill then stays in effect too long.
    let one_day = changed("one-day", |spec| {
        replace(&spec.join(doc), "days: 36500", "days: 1");
    });
    assert_only(&one_day, "drill.md", &["drill-valid-too-long"]);
}

#[trace("FR-011-AC-2")]
#[test]
fn a_backup_missing_a_value_or_link_is_refused() {
    let system = "  - {type: backs_up, target: \"ix://example-org/example-kb/AST-001\"}\n";
    let two = "  - {type: backs_up, target: \"ix://example-org/example-kb/AST-001\"}\n  - {type: backs_up, target: \"ix://example-org/example-kb/AST-002\"}\n";
    let doc = "backup.md";
    assert_each_refused(&[
        ("no-interval", doc, "interval_minutes: 15\n", ""),
        ("no-retention", doc, "retention_days: 35\n", ""),
        (
            "zero-retention",
            doc,
            "retention_days: 35",
            "retention_days: 0",
        ),
        ("date-without-result", doc, "check_result: passed\n", ""),
        ("result-without-date", doc, "checked_on: 2026-12-01\n", ""),
        (
            "unknown-result",
            doc,
            "check_result: passed",
            "check_result: ok",
        ),
        (
            "month-13",
            doc,
            "checked_on: 2026-12-01",
            "checked_on: 2026-13-01",
        ),
        ("no-location", doc, "\n## Location\n", "\n## Place\n"),
        ("no-key", doc, "\n## Key\n", "\n## Secret\n"),
        ("no-key-holder", doc, "\n## Key Held At\n", "\n## Holder\n"),
        (
            "empty-location",
            doc,
            "`Backup account, second region, bucket orders-db`",
            "",
        ),
        ("no-system", doc, system, ""),
        ("two-systems", doc, system, two),
        (
            "same-system-twice",
            doc,
            system,
            &format!("{system}{system}"),
        ),
    ]);
    // A backup that was never checked states neither key.
    assert_each_accepted(&[(
        "never-checked",
        doc,
        "checked_on: 2026-12-01\ncheck_result: passed\n",
        "",
    )]);
}

#[trace("FR-011-AC-2")]
#[test]
fn a_recovery_drill_missing_a_value_is_refused() {
    let doc = "drill.md";
    let end = "  end: 2125-01-01\n";
    assert_each_refused(&[
        ("no-source", doc, "record_source: exercise\n", ""),
        (
            "other-source",
            doc,
            "record_source: exercise",
            "record_source: guess",
        ),
        (
            "no-environment",
            doc,
            "environment: \"recovery sandbox\"\n",
            "",
        ),
        ("blank-environment", doc, "\"recovery sandbox\"", "\"  \""),
        ("no-started", doc, "started: 2026-12-01T02:00:00Z\n", ""),
        ("no-ended", doc, "ended: 2026-12-01T04:30:00Z\n", ""),
        (
            "no-seconds",
            doc,
            "started: 2026-12-01T02:00:00Z",
            "started: 2026-12-01T02:00Z",
        ),
        (
            "local-time",
            doc,
            "started: 2026-12-01T02:00:00Z",
            "started: 2026-12-01T02:00+02:00",
        ),
        (
            "date-only",
            doc,
            "ended: 2026-12-01T04:30:00Z",
            "ended: 2026-12-01",
        ),
        ("no-result", doc, "result: passed\n", ""),
        ("other-result", doc, "result: passed\n", "result: partial\n"),
        ("no-downtime", doc, "measured_downtime_minutes: 150\n", ""),
        ("no-data-loss", doc, "measured_data_loss_minutes: 10\n", ""),
        (
            "no-validity",
            doc,
            "validity_interval:\n  start: 2026-12-01T04:30:00Z\n  end: 2125-01-01\n",
            "",
        ),
        ("no-validity-end", doc, end, ""),
        (
            "no-validity-start",
            doc,
            "  start: 2026-12-01T04:30:00Z\n",
            "",
        ),
        ("no-steps", doc, "\n## Steps\n", "\n## Notes\n"),
    ]);
}

#[trace("FR-011-AC-2")]
#[test]
fn a_recovery_drill_with_a_missing_or_second_link_is_refused() {
    let mut failures = Vec::new();
    for (verb, target) in [
        ("drills", "AST-001"),
        ("follows", "RUN-001"),
        ("restores_from", "BKP-001"),
        ("measured_against", "RTG-001"),
        ("performed_by", "PRN-001"),
    ] {
        let line =
            format!("  - {{type: {verb}, target: \"ix://example-org/example-kb/{target}\"}}\n");
        let missing = changed(&format!("no-{verb}"), |spec| {
            replace(&spec.join("drill.md"), &line, "");
        });
        if missing.success {
            failures.push(format!("no {verb}"));
        }
        let twice = changed(&format!("two-{verb}"), |spec| {
            replace(&spec.join("drill.md"), &line, &format!("{line}{line}"));
        });
        // Several people may run one drill; every other link is single.
        if twice.success != (verb == "performed_by") {
            failures.push(format!("two {verb}: {}", twice.findings.join("\n")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_each_refused(&[
        (
            "drills-a-runbook",
            "drill.md",
            "example-kb/AST-001",
            "example-kb/RUN-001",
        ),
        (
            "restores-from-a-target",
            "drill.md",
            "example-kb/BKP-001",
            "example-kb/RTG-001",
        ),
    ]);
}

#[trace("FR-011-AC-4")]
#[test]
fn a_passed_drill_has_no_failed_or_unrun_step() {
    let doc = "drill.md";
    let step = "| Check order totals | passed | 2026-12-01T04:30:00Z |";
    assert_each_refused(&[
        (
            "failed-step",
            doc,
            step,
            "| Check order totals | failed | 2026-12-01T04:30:00Z |",
        ),
        (
            "unrun-step",
            doc,
            step,
            "| Check order totals | not-run | |",
        ),
        (
            "unknown-step-result",
            doc,
            step,
            "| Check order totals | skipped | |",
        ),
        (
            "nameless-step",
            doc,
            step,
            "| | passed | 2026-12-01T04:30:00Z |",
        ),
        (
            "bad-finish",
            doc,
            step,
            "| Check order totals | passed | soon |",
        ),
    ]);
}

#[trace("FR-011-AC-4")]
#[test]
fn a_step_cut_off_by_a_blank_line_is_reported() {
    let step = "| Check order totals | passed | 2026-12-01T04:30:00Z |";
    for (label, row) in [
        (
            "cut-off-failed",
            "| Check order totals | failed | 2026-12-01T04:30:00Z |",
        ),
        ("cut-off-unrun", "| Check order totals | not-run | |"),
    ] {
        let run = changed(label, |spec| {
            replace(&spec.join("drill.md"), step, &format!("\n{row}"));
        });
        let reported = run
            .findings
            .iter()
            .any(|line| line.contains("drill.md") && line.contains("row-outside-table"));
        assert!(
            !run.success && reported,
            "{label}: {}",
            run.findings.join("\n")
        );
    }
}

#[trace("FR-011-AC-2", "FR-011-AC-4")]
#[test]
fn a_failed_drill_states_its_corrective_actions() {
    let actions = "## Corrective Actions\n\n| Action | Reference |\n|---|---|\n| Raise restore throughput | TASK-12 |\n";
    let failed = |label: &str, tail: &str| {
        changed(label, |spec| {
            let drill = spec.join("drill.md");
            replace(&drill, "result: passed\n", "result: failed\n");
            replace(
                &drill,
                "| Check order totals | passed | 2026-12-01T04:30:00Z |",
                "| Check order totals | not-run | |",
            );
            let text = fs::read_to_string(&drill).expect("drill");
            fs::write(&drill, format!("{text}\n{tail}")).expect("drill");
        })
    };
    // The only drill has failed, so the critical system is still reported, and
    // nothing else is.
    let kept = failed("failed-kept", actions);
    assert!(!kept.findings.is_empty());
    assert!(
        kept.findings
            .iter()
            .all(|line| line.contains("critical-system-without-passed-drill")),
        "{}",
        kept.findings.join("\n")
    );
    for (label, tail) in [
        ("no-actions", ""),
        (
            "header-only",
            "## Corrective Actions\n\n| Action | Reference |\n|---|---|\n",
        ),
        (
            "no-reference",
            "## Corrective Actions\n\n| Action | Reference |\n|---|---|\n| Retry | |\n",
        ),
    ] {
        let run = failed(label, tail);
        assert!(
            !run.success && run.findings.iter().any(|line| line.contains("drill.md")),
            "{label}: {}",
            run.findings.join("\n")
        );
    }
}

/// Every check the recovery declarations report under.
const CHECKS: [&str; 9] = [
    "critical-system-without-owner",
    "critical-system-without-backup",
    "critical-system-without-passed-drill",
    "drill-over-target",
    "drill-valid-too-long",
    "drill-clock-order",
    "drill-of-another-system",
    "restore-order",
    "cyclic-depends_on",
];

/// The checks that fail validation without `--strict`.
const ERRORS: [&str; 5] = [
    "drill-over-target",
    "drill-valid-too-long",
    "drill-clock-order",
    "drill-of-another-system",
    "restore-order",
];

/// The run failed, and every finding is on `document` under one of `checks`,
/// each of which is reported, as an error where it is listed as one.
#[track_caller]
fn assert_only(run: &Run, document: &str, checks: &[&str]) {
    let found = run.findings.join("\n");
    assert!(!run.success, "passed: {found}");
    for check in checks {
        let lines: Vec<&String> = run
            .findings
            .iter()
            .filter(|line| line.contains(check))
            .collect();
        assert!(!lines.is_empty(), "no {check}: {found}");
        for line in lines {
            assert!(line.contains(document), "{check} not on {document}: {line}");
            assert_eq!(
                line.starts_with("warning:"),
                !ERRORS.contains(check),
                "severity: {line}"
            );
        }
    }
    let other: Vec<&String> = run
        .findings
        .iter()
        .filter(|line| !checks.iter().any(|check| line.contains(check)))
        .collect();
    assert!(other.is_empty(), "unexpected: {other:?}");
}

#[track_caller]
fn assert_clean(run: &Run) {
    assert!(
        run.success && run.findings.is_empty(),
        "{}",
        run.findings.join("\n")
    );
}

/// Validate a copy of the corpus after each `(document, from, to)` edit.
fn edited(label: &str, edits: &[(&str, &str, &str)]) -> Run {
    changed(label, |spec| {
        for (document, from, to) in edits {
            replace(&spec.join(document), from, to);
        }
    })
}

/// The checks reported against the critical system after `change`.
fn reported(label: &str, change: impl FnOnce(&Path)) -> Vec<&'static str> {
    let run = changed(label, change);
    CHECKS
        .into_iter()
        .filter(|check| check.starts_with("critical-system"))
        .filter(|check| {
            run.findings
                .iter()
                .any(|line| line.contains("asset.md") && line.contains(check))
        })
        .collect()
}

fn remove(spec: &Path, document: &str) {
    fs::remove_file(spec.join(document)).expect("remove fixture");
}

const OWNER_ROW: &str = "| owner | owned_by_unit | ix://example-org/example-kb/UNT-001 | 0..1 |";

#[trace("FR-011-AC-3")]
#[test]
fn a_critical_system_without_an_owner_backup_or_passed_drill_is_reported() {
    let none = Vec::<&str>::new();
    let owner = ["critical-system-without-owner"];
    let backup = ["critical-system-without-backup"];
    let drill = ["critical-system-without-passed-drill"];
    let edit = |label: &str, document: &str, from: &str, to: &str| {
        reported(label, |spec| replace(&spec.join(document), from, to))
    };
    assert_eq!(reported("complete", |_| {}), none);
    for (label, row) in [
        ("no-owner", String::new()),
        ("owner-not-loaded", OWNER_ROW.replace("UNT-001", "UNT-999")),
        ("owner-is-a-person", OWNER_ROW.replace("UNT-001", "PRN-001")),
        (
            "owner-other-verb",
            OWNER_ROW.replace("owned_by_unit", "depends_on"),
        ),
    ] {
        let found = edit(label, "asset.md", OWNER_ROW, &row);
        assert_eq!(found, owner, "{label}");
    }
    assert_eq!(
        reported("no-backup", |spec| remove(spec, "backup.md")),
        backup
    );
    assert_eq!(reported("no-drill", |spec| remove(spec, "drill.md")), drill);
    assert_eq!(
        edit("failed", "drill.md", "result: passed\n", "result: failed\n"),
        drill
    );
    let validity = "start: 2026-12-01T04:30:00Z\n  end: 2125-01-01";
    for (label, interval) in [
        ("expired", "start: 2020-01-01\n  end: 2020-06-01"),
        ("not-yet-valid", "start: 2100-01-01\n  end: 2125-01-01"),
        ("inverted", "start: 2026-12-01\n  end: 2026-01-01"),
    ] {
        assert_eq!(
            edit(label, "drill.md", validity, interval),
            drill,
            "{label}"
        );
    }
    assert_eq!(
        edit(
            "other-systems-drill",
            "drill.md",
            "example-kb/AST-001",
            "example-kb/AST-002"
        ),
        drill
    );
    assert_eq!(
        edit(
            "other-systems-backup",
            "backup.md",
            "example-kb/AST-001",
            "example-kb/AST-002"
        ),
        backup
    );
    // Only a critical system owes them.
    assert_eq!(
        reported("not-critical", |spec| {
            remove(spec, "backup.md");
            remove(spec, "drill.md");
            replace(&spec.join("asset.md"), OWNER_ROW, "");
            replace(
                &spec.join("asset.md"),
                "criticality: critical",
                "criticality: high",
            );
        }),
        none
    );
}

#[trace("FR-011-AC-4")]
#[test]
fn a_passed_drill_over_its_target_is_reported() {
    let doc = "drill.md";
    let downtime = "downtime_minutes: 150";
    let loss = "data_loss_minutes: 10";
    assert_clean(&edited(
        "at-the-limits",
        &[
            (doc, downtime, "downtime_minutes: 240"),
            (doc, loss, "data_loss_minutes: 15"),
        ],
    ));
    for (label, from, to) in [
        ("over-downtime", downtime, "downtime_minutes: 241"),
        ("over-loss", loss, "data_loss_minutes: 16"),
    ] {
        let run = edited(label, &[(doc, from, to)]);
        assert_only(&run, doc, &["drill-over-target"]);
    }
    let zero_limit = edited(
        "zero-loss-limit",
        &[("target.md", "loss_minutes: 15", "loss_minutes: 0")],
    );
    assert_only(&zero_limit, doc, &["drill-over-target"]);
    // A failed drill states what it measured; it is not held to the target.
    let failed = changed("failed-over-target", |spec| {
        let drill = spec.join(doc);
        replace(&drill, "result: passed\n", "result: failed\n");
        replace(&drill, downtime, "downtime_minutes: 9000");
        let text = fs::read_to_string(&drill).expect("drill");
        fs::write(
            &drill,
            format!("{text}\n## Corrective Actions\n\n| Action | Reference |\n|---|---|\n| Retry | TASK-1 |\n"),
        )
        .expect("drill");
    });
    assert_only(
        &failed,
        "asset.md",
        &["critical-system-without-passed-drill"],
    );
    // A target that cannot be read is never a pass.
    let unread = edited(
        "target-not-loaded",
        &[(doc, "example-kb/RTG-001", "example-kb/RTG-999")],
    );
    assert!(!unread.success);
    for check in ["drill-over-target", "drill-of-another-system"] {
        assert!(
            unread.findings.iter().any(|line| line.contains(check)),
            "{check}: {}",
            unread.findings.join("\n")
        );
    }
}

#[trace("FR-011-AC-6")]
#[test]
fn a_drill_in_effect_longer_than_the_test_interval_is_reported() {
    let doc = "drill.md";
    let interval = ("target.md", "days: 36500", "days: 180");
    let end = "end: 2125-01-01";
    // `ended` is 2026-12-01T04:30:00Z, so 180 days later is 2027-05-30T04:30:00Z.
    for (label, to) in [
        ("end-on-the-limit-day", "end: 2027-05-30"),
        ("end-at-the-limit", "end: 2027-05-30T04:30:00Z"),
    ] {
        assert_clean(&edited(label, &[interval, (doc, end, to)]));
    }
    for (label, to) in [
        ("a-second-late", "end: 2027-05-30T04:30:01Z"),
        ("a-day-late", "end: 2027-05-31"),
        ("far-end", "end: 2125-01-01"),
    ] {
        let edits: &[(&str, &str, &str)] = if to == end {
            &[interval]
        } else {
            &[interval, (doc, end, to)]
        };
        assert_only(&edited(label, edits), doc, &["drill-valid-too-long"]);
    }
    // An `ended` far in the future cannot stretch the validity.
    let stretched = edited(
        "future-ended",
        &[
            interval,
            (
                doc,
                "ended: 2026-12-01T04:30:00Z",
                "ended: 2124-12-01T04:30:00Z",
            ),
            (
                doc,
                "started: 2026-12-01T02:00:00Z",
                "started: 2124-12-01T02:00:00Z",
            ),
        ],
    );
    assert_only(
        &stretched,
        doc,
        &["drill-valid-too-long", "drill-clock-order"],
    );
}

#[trace("FR-011-AC-4")]
#[test]
fn a_drill_that_ends_before_it_starts_is_reported() {
    let doc = "drill.md";
    let started = "started: 2026-12-01T02:00:00Z";
    assert_clean(&edited(
        "instant",
        &[(doc, started, "started: 2026-12-01T04:30:00Z")],
    ));
    let run = edited(
        "backwards",
        &[(doc, started, "started: 2026-12-01T04:31:00Z")],
    );
    assert_only(&run, doc, &["drill-clock-order"]);
}

#[trace("FR-011-AC-8")]
#[test]
fn a_drill_that_ends_after_its_validity_starts_is_reported() {
    let doc = "drill.md";
    let start = "start: 2026-12-01T04:30:00Z";
    assert_clean(&edited("next-day", &[(doc, start, "start: 2026-12-02")]));
    for (label, to) in [
        ("a-second-early", "start: 2026-12-01T04:29:59Z"),
        // A date alone is its midnight, before the drill ended.
        ("same-date", "start: 2026-12-01"),
    ] {
        let run = edited(label, &[(doc, start, to)]);
        assert_only(&run, doc, &["drill-clock-order"]);
    }
    // A drill still to come, with a validity that has already started.
    let planned = edited(
        "planned",
        &[
            (
                doc,
                "ended: 2026-12-01T04:30:00Z",
                "ended: 2124-12-01T04:30:00Z",
            ),
            (
                doc,
                "started: 2026-12-01T02:00:00Z",
                "started: 2124-12-01T02:00:00Z",
            ),
        ],
    );
    assert_only(&planned, doc, &["drill-clock-order"]);
}

const ORDER_ROWS: &str = "| 1 | AST-001 |\n| 2 | AST-002 |";

#[trace("FR-011-AC-3")]
#[test]
fn a_drill_that_uses_another_systems_records_is_reported() {
    let other_target = edited(
        "other-target",
        &[("target.md", "example-kb/AST-001", "example-kb/AST-002")],
    );
    assert_only(&other_target, "drill.md", &["drill-of-another-system"]);
    let other_backup = edited(
        "other-backup",
        &[("backup.md", "example-kb/AST-001", "example-kb/AST-002")],
    );
    assert!(!other_backup.success);
    assert!(
        other_backup
            .findings
            .iter()
            .any(|line| line.contains("drill.md") && line.contains("drill-of-another-system")),
        "{}",
        other_backup.findings.join("\n")
    );
    // A followed runbook lists the drilled system in its restore order.
    assert_clean(&edited(
        "one-system",
        &[("runbook.md", ORDER_ROWS, "| 1 | AST-001 |")],
    ));
    let no_section = edited(
        "no-order",
        &[("runbook.md", "\n## Restore Order\n", "\n## Order Notes\n")],
    );
    assert_only(&no_section, "drill.md", &["drill-of-another-system"]);
    // AST-002 loses its dependency, so no order rule adds a second finding.
    let unlisted = changed("unlisted", |spec| {
        replace(&spec.join("runbook.md"), ORDER_ROWS, "| 1 | AST-002 |");
        let other = spec.join("asset-other.md");
        let text = fs::read_to_string(&other).expect("asset-other.md");
        let (kept, _) = text.split_once("\n## Relationships\n").expect("dependency");
        fs::write(&other, kept).expect("asset-other.md");
    });
    assert_only(&unlisted, "drill.md", &["drill-of-another-system"]);
}

#[trace("FR-011-AC-5")]
#[test]
fn a_restore_order_that_ignores_a_dependency_is_reported() {
    let doc = "runbook.md";
    // AST-002 depends on AST-001.
    for (label, rows) in [
        ("gaps", "| 10 | AST-001 |\n| 30 | AST-002 |"),
        ("rows-reordered", "| 2 | AST-002 |\n| 1 | AST-001 |"),
        (
            "address",
            "| 1 | ix://example-org/example-kb/AST-001 |\n| 2 | AST-002 |",
        ),
        ("file-link", "| 1 | [orders](asset.md) |\n| 2 | `AST-002` |"),
    ] {
        assert_clean(&edited(label, &[(doc, ORDER_ROWS, rows)]));
    }
    for (label, rows) in [
        ("swapped", "| 2 | AST-001 |\n| 1 | AST-002 |"),
        ("same-number", "| 1 | AST-001 |\n| 1 | AST-002 |"),
        ("twice", "| 1 | AST-001 |\n| 2 | AST-002 |\n| 3 | AST-002 |"),
        ("not-a-system", "| 1 | AST-001 |\n| 2 | PRN-001 |"),
    ] {
        let run = edited(label, &[(doc, ORDER_ROWS, rows)]);
        assert_only(&run, doc, &["restore-order"]);
    }
    // An unknown system also leaves the drill's runbook naming nothing.
    let unknown = edited(
        "unknown",
        &[(doc, ORDER_ROWS, "| 1 | AST-001 |\n| 2 | AST-999 |")],
    );
    for check in ["restore-order", "drill-of-another-system"] {
        assert!(
            unknown.findings.iter().any(|line| line.contains(check)),
            "{check}: {}",
            unknown.findings.join("\n")
        );
    }
    let omitted = edited(
        "omitted",
        &[
            (doc, ORDER_ROWS, "| 1 | AST-002 |"),
            ("drill.md", "example-kb/RUN-001", "example-kb/RUN-999"),
        ],
    );
    assert!(
        omitted
            .findings
            .iter()
            .any(|line| line.contains(doc) && line.contains("restore-order")),
        "{}",
        omitted.findings.join("\n")
    );
}

#[trace("FR-011-AC-5")]
#[test]
fn a_restore_order_that_ignores_what_a_system_runs_on_is_reported() {
    // AST-002 runs on AST-001.
    let runs_on = ("asset-other.md", "| depends_on |", "| runs_on |");
    assert_clean(&edited("runs-on-ordered", &[runs_on]));
    let swapped = edited(
        "runs-on-swapped",
        &[
            runs_on,
            ("runbook.md", ORDER_ROWS, "| 2 | AST-001 |\n| 1 | AST-002 |"),
        ],
    );
    assert_only(&swapped, "runbook.md", &["restore-order"]);
}

#[trace("FR-011-AC-5")]
#[test]
fn a_cycle_of_runs_on_links_is_reported() {
    let cycle = changed("runs-on-cycle", |spec| {
        replace(
            &spec.join("asset-other.md"),
            "| depends_on |",
            "| runs_on |",
        );
        replace(
            &spec.join("asset.md"),
            OWNER_ROW,
            &format!(
                "{OWNER_ROW}\n| host | runs_on | ix://example-org/example-kb/AST-002 | 0..* |"
            ),
        );
    });
    assert!(!cycle.success);
    for check in ["cyclic-runs_on", "restore-order"] {
        assert!(
            cycle.findings.iter().any(|line| line.contains(check)),
            "{check}: {}",
            cycle.findings.join("\n")
        );
    }
}

#[trace("FR-011-AC-2")]
#[test]
fn a_restore_order_is_a_number_and_a_system() {
    let row = "| 2 | AST-002 |";
    assert_each_refused(&[
        ("words", "runbook.md", row, "| second | AST-002 |"),
        ("signed", "runbook.md", row, "| -1 | AST-002 |"),
        ("no-number", "runbook.md", row, "| | AST-002 |"),
        ("no-system", "runbook.md", row, "| 2 | |"),
    ]);
}

#[trace("FR-011-AC-5")]
#[test]
fn a_cycle_of_system_dependencies_is_reported() {
    let cycle = changed("cycle", |spec| {
        replace(
            &spec.join("asset.md"),
            OWNER_ROW,
            &format!(
                "{OWNER_ROW}\n| feeds | depends_on | ix://example-org/example-kb/AST-002 | 0..* |"
            ),
        );
    });
    assert!(!cycle.success);
    for check in ["cyclic-depends_on", "restore-order"] {
        assert!(
            cycle.findings.iter().any(|line| line.contains(check)),
            "{check}: {}",
            cycle.findings.join("\n")
        );
    }
}

#[trace("FR-011-AC-9")]
#[test]
fn the_module_loads_without_the_governance_module() {
    // Without that module there is no record of a person for an alert to name.
    let dir = scratch("without-governance");
    copy_tree(&fixtures().join("valid"), &dir);
    let spec = dir.join("spec");
    remove(&spec, "principal.md");
    let recipient = "\nrelationships:\n  - {type: escalates_to, target: \"ix://example-org/example-kb/PRN-001\"}";
    let alerts = ["alert.md", "alert-without-invariants.md"];
    for alert in alerts {
        replace(&spec.join(alert), recipient, "");
    }
    let run = |flags: &[&str]| {
        let output = Command::new(quire())
            .args(["validate", "--okf"])
            .args(flags)
            .arg("--module")
            .arg(root().join("spec_objects_operational"))
            .arg("--repo")
            .arg(format!("example-org/example-kb={}", dir.display()))
            .output()
            .expect("run quire validate; run `make modules`");
        let text = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let lines: Vec<String> = text.lines().map(str::to_string).collect();
        (output.status.success(), corpus_findings(&lines, &dir), text)
    };
    let (success, _, text) = run(&[]);
    assert!(success, "{text}");
    // Under `--strict` the only findings are the checks matching nothing and one
    // on each alert, which nobody gets.
    let (_, findings, text) = run(&["--strict"]);
    let (unmatched, other): (Vec<&String>, Vec<&String>) = findings
        .iter()
        .partition(|line| line.ends_with("[undeclared-relation-vocabulary]"));
    assert!(!unmatched.is_empty(), "{text}");
    assert_eq!(other.len(), alerts.len(), "{text}");
    for alert in alerts {
        assert!(
            other
                .iter()
                .any(|line| line.contains(&format!("/{alert}: "))
                    && line.ends_with("[alert-without-recipient]")),
            "{alert}: {text}"
        );
    }
    // The documented settings for a repository without the governance records.
    let (success, findings, text) = run(&[
        "--strict",
        "--severity",
        "trace:undeclared-relation-vocabulary=off",
        "--severity",
        "trace:alert-without-recipient=off",
    ]);
    assert!(success && findings.is_empty(), "{text}");
    let _ = fs::remove_dir_all(&dir);
}

#[trace("FR-011-AC-9")]
#[test]
#[ignore = "needs MODULES_DIR holding the governance module; run `make test-governance`"]
fn the_checks_fire_against_the_real_governance_module() {
    let modules = std::env::var_os("MODULES_DIR").map(PathBuf::from);
    assert!(
        modules.is_some_and(|dir| dir.join("spec-objects-governance/manifest.yaml").is_file()),
        "MODULES_DIR holds no spec-objects-governance module"
    );
    assert_clean(&validate(&corpus()));
    assert_eq!(
        reported("real-no-owner", |spec| replace(
            &spec.join("asset.md"),
            OWNER_ROW,
            &OWNER_ROW.replace("owned_by_unit", "depends_on"),
        )),
        ["critical-system-without-owner"]
    );
    assert_eq!(
        reported("real-no-backup", |spec| remove(spec, "backup.md")),
        ["critical-system-without-backup"]
    );
    assert_eq!(
        reported("real-no-drill", |spec| remove(spec, "drill.md")),
        ["critical-system-without-passed-drill"]
    );
    let swapped = ("runbook.md", ORDER_ROWS, "| 2 | AST-001 |\n| 1 | AST-002 |");
    assert_only(
        &edited("real-depends-on", &[swapped]),
        "runbook.md",
        &["restore-order"],
    );
    let runs_on = ("asset-other.md", "| depends_on |", "| runs_on |");
    assert_only(
        &edited("real-runs-on", &[runs_on, swapped]),
        "runbook.md",
        &["restore-order"],
    );
}
