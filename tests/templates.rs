//! Each shipped template validates against this module with no error.
//!
//! A template is checked alone, so warnings that only a corpus resolves (type
//! cells naming other templates, unchecked OCL) are allowed; the valid corpus
//! carries the same declarations, with `filament` clauses, under `--strict`.

mod support;

use std::fs;
use std::process::Command;

use support::{module_args, quire, root};

/// The `semantic.exports` list of the manifest.
fn exports() -> Vec<String> {
    let manifest = fs::read_to_string(root().join("spec_objects_operational/manifest.yaml"))
        .expect("manifest");
    manifest
        .lines()
        .skip_while(|line| line.trim() != "exports:")
        .skip(1)
        .take_while(|line| line.trim_start().starts_with("- "))
        .map(|line| line.trim_start()[2..].trim().to_string())
        .collect()
}

/// Implements: FR-005-AC-1, FR-003-AC-4.
#[test]
fn every_template_validates_with_no_error() {
    let dir = root().join("spec_objects_operational").join("templates");
    let mut templates: Vec<_> = fs::read_dir(&dir)
        .expect("templates dir")
        .map(|entry| entry.expect("template").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    templates.sort();
    let exported = exports();
    assert_eq!(exported.len(), 20, "{exported:?}");
    for name in &exported {
        assert!(
            dir.join(format!("{name}.md")).is_file(),
            "no template for {name}"
        );
    }
    let mut failures = Vec::new();
    for template in templates {
        // These templates contain real cross-record links. Their strict
        // validation belongs to the complete recovery corpus, which carries
        // the synthetic governed assets and actors they name.
        if matches!(
            template.file_name().and_then(|name| name.to_str()),
            Some(
                "recovery_plan.md"
                    | "recovery_plan_continuity.md"
                    | "recovery_draft.md"
                    | "outage_cost.md"
                    | "incident_plan.md"
                    | "incident_exercise.md"
            )
        ) {
            continue;
        }
        let output = Command::new(quire())
            .arg("validate")
            .args(module_args())
            .arg(&template)
            .output()
            .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
        let path = template.display().to_string();
        let text = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let errors: Vec<&str> = text
            .lines()
            .filter(|line| line.contains(&path) && !line.starts_with("warning:"))
            .collect();
        if !output.status.success() || !errors.is_empty() {
            failures.push(format!("{path}:\n  {}", errors.join("\n  ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
