//! What Quire's loader and linter do with this module's manifest: an unknown
//! `semantic` key is refused by name, and the advisory lint rule flags a value
//! outside its vocabulary.

mod support;

use ix_trace_rs::trace;
use std::fs;
use std::path::Path;
use std::process::Command;

use support::{copy_tree, fixtures, module_args, quire, root, scratch};

const MODULE_DIR: &str = "spec_objects_operational";

fn run(command: &mut Command) -> (bool, String) {
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    (output.status.success(), text)
}

/// Implements: FR-003-AC-6, FR-003-CON-1.
#[test]
fn an_unknown_semantic_key_is_refused_naming_the_key() {
    let dir = scratch("unknown-key");
    let module = dir.join(MODULE_DIR);
    copy_tree(&root().join(MODULE_DIR), &module);
    let manifest = module.join("manifest.yaml");
    let text = fs::read_to_string(&manifest).expect("manifest");
    let changed = text.replacen(
        "\n  contract_version: 1.0.0\n",
        "\n  contract_version: 1.0.0\n  foo: bar\n",
        1,
    );
    assert_ne!(changed, text);
    fs::write(&manifest, changed).expect("write manifest");
    // The changed copy stands in for this module, last in the list, beside the
    // module it depends on.
    let mut modules = module_args();
    *modules.last_mut().expect("own module") = module.display().to_string();
    let (success, output) = run(Command::new(quire())
        .args(["validate", "--okf", "--strict"])
        .args(modules)
        .arg("--repo")
        .arg(format!(
            "example-org/example-kb={}",
            fixtures().join("valid").display()
        )));
    let _ = fs::remove_dir_all(&dir);
    assert!(!success, "{output}");
    assert!(
        output.contains("semantic.unknown-key") && output.contains("unknown key(s) foo"),
        "{output}"
    );
}

fn lint(document: &Path) -> String {
    run(Command::new(quire())
        .arg("lint")
        .arg("--module")
        .arg(root().join(MODULE_DIR))
        .arg(document))
    .1
}

/// Implements: FR-003-AC-8.
#[test]
fn the_configuration_scope_lint_rule_flags_a_scope_outside_its_vocabulary() {
    let corpus = fixtures().join("valid/spec/configuration.md");
    assert!(!lint(&corpus).contains("configuration-scope"));

    let text = fs::read_to_string(&corpus).expect("configuration.md");
    let changed = text.replacen(
        "| max_upload_size_mb | runtime |",
        "| max_upload_size_mb | boot |",
        1,
    );
    assert_ne!(changed, text);
    let dir = scratch("lint");
    let bad = dir.join("configuration.md");
    fs::write(&bad, changed).expect("write");
    let findings = lint(&bad);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        findings.contains("warning: configuration-scope: section 'Configuration' column 'Scope'")
            && findings.contains("value 'boot' is not one of [creation, runtime, session]"),
        "{findings}"
    );
}

#[trace("FR-007-AC-3")]
#[test]
fn the_incident_lint_rules_flag_a_notice_kind_and_a_recovery_result() {
    let corpus = fixtures().join("valid/spec/incident.md");
    let clean = lint(&corpus);
    assert!(
        !clean.contains("incident-notice-kind") && !clean.contains("incident-recovery-result"),
        "{clean}"
    );

    let text = fs::read_to_string(&corpus).expect("incident.md");
    let changed = text
        .replacen(
            "| Affected customers | customer |",
            "| Affected customers | press |",
            1,
        )
        .replacen("for 15 minutes | passed |", "for 15 minutes | done |", 1);
    assert_ne!(changed, text);
    let dir = scratch("lint-incident");
    let bad = dir.join("incident.md");
    fs::write(&bad, changed).expect("write");
    let findings = lint(&bad);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        findings.contains("warning: incident-notice-kind: section 'Notices' column 'Kind'")
            && findings.contains("value 'press' is not one of")
            && findings
                .contains("warning: incident-recovery-result: section 'Recovery' column 'Result'")
            && findings.contains("value 'done' is not one of [passed, failed, pending]"),
        "{findings}"
    );

    let configuration = fixtures().join("valid/spec/configuration.md");
    let text = fs::read_to_string(&configuration).expect("configuration.md");
    let changed = format!(
        "{text}\n## Notices\n\n| Recipient | Kind | Due | Sent | Reference |\n|---|---|---|---|---|\n| Customer | press | soon | now | test |\n\n## Recovery\n\n| Step | Done At | Check | Result |\n|---|---|---|---|\n| Test | now | check | done |\n"
    );
    let dir = scratch("lint-other-archetype");
    let other = dir.join("configuration.md");
    fs::write(&other, changed).expect("write configuration with incident sections");
    let findings = lint(&other);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        !findings.contains("incident-notice-kind")
            && !findings.contains("incident-recovery-result"),
        "incident vocabulary rules must not lint other archetypes:\n{findings}"
    );
}
