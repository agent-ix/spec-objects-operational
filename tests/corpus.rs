//! Validate the fixture corpus with Quire under `--strict`.
//!
//! - `tests/fixtures/valid` must pass. The only findings allowed are the
//!   bundle-level findings a corpus without requirement documents raises.
//! - Each `tests/fixtures/invalid/<case>` overlays its files on the valid
//!   corpus and must fail with every diagnostic named in
//!   `expected-diagnostic.txt` (one per line), reported against one of the
//!   case's own files.

mod support;

use ix_trace_rs::trace;
use std::fs;
use std::path::{Path, PathBuf};

use support::{copy_tree, corpus_findings, files, fixtures, scratch, validate};

#[trace("FR-007-AC-1")]
#[test]
fn incident_notice_and_recovery_tables_are_optional_as_complete_sections() {
    let valid = fixtures().join("valid");
    let with_tables = validate(&valid);
    assert!(
        with_tables.success,
        "incident with both tables should validate:\n{}",
        with_tables.lines.join("\n")
    );

    let dir = scratch("incident-without-optional-tables");
    copy_tree(&valid, &dir);
    let incident = dir.join("spec/incident.md");
    let source = fs::read_to_string(&incident).expect("incident fixture");
    let without_tables = source
        .split_once("\n## Notices\n")
        .map(|(prefix, _)| format!("{prefix}\n"))
        .expect("fixture has Notices section");
    fs::write(&incident, without_tables).expect("write incident without optional tables");
    let outcome = validate(&dir);
    let findings = corpus_findings(&outcome.lines, &dir);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        outcome.success && findings.is_empty(),
        "incident without either optional table should validate:\n{}",
        findings.join("\n")
    );
}

#[trace("FR-007-AC-6")]
#[test]
fn prose_only_optional_incident_sections_are_refused() {
    let valid = fixtures().join("valid");
    let source = fs::read_to_string(valid.join("spec/incident.md")).expect("incident fixture");

    for heading in ["Notices", "Recovery"] {
        let dir = scratch(&format!("incident-prose-only-{heading}"));
        copy_tree(&valid, &dir);
        let incident = dir.join("spec/incident.md");
        let without_tables = source
            .split_once("\n## Notices\n")
            .map(|(prefix, _)| format!("{prefix}\n## {heading}\n\nNo records have been added.\n"))
            .expect("fixture has Notices section");
        fs::write(&incident, without_tables).expect("write prose-only incident section");
        let outcome = validate(&dir);
        let findings = corpus_findings(&outcome.lines, &dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(
            !outcome.success
                && findings.iter().any(|finding| {
                    finding
                        .to_ascii_lowercase()
                        .contains(&heading.to_ascii_lowercase())
                }),
            "prose-only {heading} section should be refused:\n{}",
            findings.join("\n")
        );
    }
}

#[trace("FR-007-AC-6")]
#[test]
fn fenced_table_examples_do_not_satisfy_optional_incident_sections() {
    let valid = fixtures().join("valid");
    let source = fs::read_to_string(valid.join("spec/incident.md")).expect("incident fixture");

    for heading in ["Notices", "Recovery"] {
        let dir = scratch(&format!("incident-fenced-example-{heading}"));
        copy_tree(&valid, &dir);
        let incident = dir.join("spec/incident.md");
        let example = if heading == "Notices" {
            "| Recipient | Kind | Due | Sent | Reference |\n|---|---|---|---|---|\n| Example | customer | today | today | Example |"
        } else {
            "| Step | Done At | Check | Result |\n|---|---|---|---|\n| Example | today | Example | passed |"
        };
        let changed = source
            .split_once("\n## Notices\n")
            .map(|(prefix, _)| format!("{prefix}\n## {heading}\n\n```markdown\n{example}\n```\n"))
            .expect("fixture has Notices section");
        fs::write(&incident, changed).expect("write fenced example");
        let outcome = validate(&dir);
        let findings = corpus_findings(&outcome.lines, &dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(
            !outcome.success
                && findings.iter().any(|finding| {
                    finding
                        .to_ascii_lowercase()
                        .contains(&heading.to_ascii_lowercase())
                }),
            "fenced {heading} example should be refused:\n{}",
            findings.join("\n")
        );
    }
}

#[trace("FR-007-AC-1")]
#[test]
fn incident_tables_without_outer_pipes_validate() {
    let valid = fixtures().join("valid");
    let dir = scratch("incident-tables-without-outer-pipes");
    copy_tree(&valid, &dir);
    let incident = dir.join("spec/incident.md");
    let source = fs::read_to_string(&incident).expect("incident fixture");
    let (before, sections) = source
        .split_once("\n## Notices\n")
        .expect("fixture has Notices section");
    let changed_sections = sections
        .lines()
        .map(|line| {
            if line.starts_with('|') && line.ends_with('|') {
                line[1..line.len() - 1].trim().to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let changed = format!("{before}\n## Notices\n{changed_sections}");
    fs::write(&incident, changed).expect("write tables without outer pipes");
    let outcome = validate(&dir);
    let findings = corpus_findings(&outcome.lines, &dir);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        outcome.success && findings.is_empty(),
        "tables without outer pipes should validate:\n{}",
        findings.join("\n")
    );
}

#[trace("FR-007-AC-2")]
#[test]
fn incident_notice_and_recovery_tables_reject_wrong_headers_by_section() {
    let valid = fixtures().join("valid");
    let source = fs::read_to_string(valid.join("spec/incident.md")).expect("incident fixture");

    for (section, old, new) in [
        (
            "Notices",
            "| Recipient | Kind | Due | Sent | Reference |",
            "| Recipient | Kind | Due | Sent | Ticket |",
        ),
        (
            "Recovery",
            "| Step | Done At | Check | Result |",
            "| Step | Done At | Check | Status |",
        ),
    ] {
        let dir = scratch(&format!("incident-wrong-{section}-header"));
        copy_tree(&valid, &dir);
        let incident = dir.join("spec/incident.md");
        let changed = source.replacen(old, new, 1);
        assert_ne!(changed, source, "fixture has {section} header");
        fs::write(&incident, changed).expect("write invalid table header");
        let outcome = validate(&dir);
        let findings = corpus_findings(&outcome.lines, &dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(
            !outcome.success
                && findings.iter().any(|finding| {
                    finding
                        .to_ascii_lowercase()
                        .contains(&section.to_ascii_lowercase())
                }),
            "wrong {section} header should be refused by section:\n{}",
            findings.join("\n")
        );
    }
}

#[test]
fn valid_corpus_passes_strict_validation() {
    let valid = fixtures().join("valid");
    let findings = corpus_findings(&validate(&valid).lines, &valid);
    assert!(
        findings.is_empty(),
        "valid corpus raised:\n{}",
        findings.join("\n")
    );
}

#[trace(
    "FR-008-AC-2",
    "FR-008-AC-3",
    "FR-008-AC-4",
    "FR-008-AC-5",
    "FR-009-AC-1"
)]
#[test]
fn each_invalid_case_raises_its_diagnostic() {
    let valid = fixtures().join("valid");
    let Ok(entries) = fs::read_dir(fixtures().join("invalid")) else {
        return;
    };
    let mut cases: Vec<PathBuf> = entries.map(|e| e.expect("case").path()).collect();
    cases.sort();
    let mut failures = Vec::new();
    for case in cases {
        let name = case
            .file_name()
            .expect("case name")
            .to_string_lossy()
            .into_owned();
        let expected: Vec<String> = fs::read_to_string(case.join("expected-diagnostic.txt"))
            .unwrap_or_else(|e| panic!("invalid/{name}/expected-diagnostic.txt: {e}"))
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        let changed: Vec<PathBuf> = files(&case)
            .into_iter()
            .filter(|path| path != Path::new("expected-diagnostic.txt"))
            .collect();
        let dir = scratch(&name);
        copy_tree(&valid, &dir);
        copy_tree(&case, &dir);
        let outcome = validate(&dir);
        let findings = corpus_findings(&outcome.lines, &dir);
        let on_changed: Vec<&String> = findings
            .iter()
            .filter(|line| {
                changed
                    .iter()
                    .any(|path| line.contains(&dir.join(path).display().to_string()))
            })
            .collect();
        let missing: Vec<&String> = expected
            .iter()
            .filter(|want| !on_changed.iter().any(|line| line.contains(want.as_str())))
            .collect();
        if outcome.success || !missing.is_empty() {
            failures.push(format!(
                "invalid/{name}: expected {missing:?} (exit ok: {})\n  {}",
                outcome.success,
                findings.join("\n  ")
            ));
        }
        let _ = fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[trace("FR-008-AC-6")]
#[test]
fn headings_of_the_declaration_types_stay_prose() {
    let dir = scratch("headings-stay-prose");
    copy_tree(&fixtures().join("valid"), &dir);
    let cases: [(&str, &[&str]); 9] = [
        ("configuration", &["Scopes", "Configures"]),
        ("migration", &["Rollback", "Migrates", "Depends On"]),
        ("sli", &["Measures"]),
        ("slo", &["Objective", "Constrains", "Depends On"]),
        ("alert", &["Conditions", "Escalates To", "References"]),
        ("runbook", &["Ordered Steps", "Remediates"]),
        (
            "incident",
            &[
                "Evidence",
                "Hazards",
                "Anomalies",
                "Correlates",
                "Breaches",
                "Triggers",
            ],
        ),
        ("deployment", &["Rollout", "Deploys", "Depends On"]),
        (
            "maintenance_plan",
            &["Maintains", "Responsible", "Feedback Channels"],
        ),
    ];
    for (object_type, headings) in cases {
        let path = dir.join(format!("spec/{object_type}.md"));
        let mut text = fs::read_to_string(&path).expect("declaration fixture");
        for heading in headings {
            text.push_str(&format!("\n## {heading}\n\n```sql\nSELECT 1;\n```\n"));
        }
        fs::write(&path, text).expect("append sections");
    }
    let outcome = validate(&dir);
    let findings = corpus_findings(&outcome.lines, &dir);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        outcome.success && findings.is_empty(),
        "sections of the declaration types should stay prose:\n{}",
        findings.join("\n")
    );
}

/// An incident and a retirement name another module's records by the
/// `assessable` role, so no such module has to be loaded.
#[trace("FR-009-AC-2")]
#[test]
fn the_module_declares_the_role_it_links_by() {
    let unknown: Vec<String> = validate(&fixtures().join("valid"))
        .lines
        .into_iter()
        .filter(|line| line.starts_with("UnknownRole") && line.contains("'assessable'"))
        .collect();
    assert_eq!(unknown, [""; 0]);
}
