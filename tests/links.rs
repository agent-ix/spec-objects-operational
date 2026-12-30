//! Links to and from types of other modules. The module under
//! `tests/fixtures/modules/spec-objects-operational-test-links` stands in for them.

mod support;

use ix_trace_rs::trace;
use std::fs;

use support::{copy_tree, corpus_findings, fixtures, scratch, validate, validate_with};

/// The findings on the valid corpus with a `(document, verb, target)` link
/// added to each named document, and a system, an initiative and a risk about
/// `risk_target` beside it.
fn findings(case: &str, links: &[(&str, &str, &str)], risk_target: &str) -> Vec<String> {
    let dir = scratch(case);
    copy_tree(&fixtures().join("valid"), &dir);
    for (document, verb, target) in links {
        let path = dir.join(format!("spec/{document}.md"));
        let source = fs::read_to_string(&path).expect("document");
        assert!(!source.contains("\nrelationships:"), "{document}");
        let link = format!(
            "\nrelationships:\n  - target: \"ix://example-org/example-kb/{target}\"\n    type: \"{verb}\"\n---\n"
        );
        fs::write(&path, source.replacen("\n---\n", &link, 1)).expect("write link");
    }
    for (id, object, link) in [
        ("SYS-201", "test_system", ""),
        ("INIT-201", "initiative", ""),
        ("RSK-201", "test_risk", risk_target),
    ] {
        let relationships = if link.is_empty() {
            String::new()
        } else {
            format!(
                "relationships:\n  - target: \"ix://example-org/example-kb/{link}\"\n    type: \"references\"\n"
            )
        };
        fs::write(
            dir.join(format!("spec/{id}.md")),
            format!(
                "---\nid: {id}\ntitle: \"{id}\"\ntype: {object}\nobject: {object}\n{relationships}---\n# {id}\n"
            ),
        )
        .expect("write record");
    }
    let module = fixtures()
        .join("modules/spec-objects-operational-test-links")
        .display()
        .to_string();
    let outcome = validate_with(&dir, &["--module", &module]);
    let found = corpus_findings(&outcome.lines, &dir);
    let _ = fs::remove_dir_all(&dir);
    found
}

#[trace("FR-009-AC-3", "FR-009-AC-4")]
#[test]
fn records_name_the_system_they_are_about_and_a_risk_names_a_plan() {
    let links = [
        "incident",
        "retirement",
        "cutover_plan",
        "cutover",
        "rollback",
    ]
    .map(|document| (document, "references", "SYS-201"));
    assert_eq!(findings("about-a-system", &links, "CPL-001"), [""; 0]);
}

#[trace("FR-009-AC-4")]
#[test]
fn a_risk_cannot_name_a_cutover() {
    let found = findings("about-a-cutover", &[], "CUT-001");
    assert!(
        found
            .iter()
            .any(|line| line.contains("RSK-201.md") && line.contains("[disallowed-edge-target]")),
        "{found:?}"
    );
}

#[trace("FR-008-AC-7", "FR-014-AC-3")]
#[test]
fn a_stage_gate_names_its_initiative_and_a_switch_the_plan_it_followed() {
    let links = [
        ("stage_gate", "references", "INIT-201"),
        ("cutover", "follows", "CPL-001"),
        ("rollback", "follows", "CPL-001"),
    ];
    assert_eq!(findings("plan-followed", &links, "SYS-201"), [""; 0]);
}

#[trace("FR-014-AC-6")]
#[test]
fn a_plan_names_what_it_moves_its_gate_and_its_runbook() {
    for (case, target) in [
        ("plan-migration", "MIG-001"),
        ("plan-deployment", "DEP-001"),
        ("plan-stage-gate", "SG-001"),
        ("plan-runbook", "RUN-001"),
    ] {
        let links = [("cutover_plan", "references", target)];
        assert_eq!(findings(case, &links, "SYS-201"), [""; 0], "{target}");
    }
}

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
