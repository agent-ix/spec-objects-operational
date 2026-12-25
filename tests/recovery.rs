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

use support::{copy_tree, corpus_findings, fixtures, module_args, quire, scratch};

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
    let dir = scratch(&format!("recovery-{label}"));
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
    assert_eq!(target["test_interval_days"], 180);

    let backup = record("backup.md");
    assert_eq!(backup["check_result"], "passed");
    assert_eq!(backup["key_held_at"], "Operations safe, sealed envelope 4");

    let drill = record("drill.md");
    assert_eq!(drill["ended"], "2026-12-01T04:30Z");
    assert_eq!(drill["measured_downtime_minutes"], 150);
    assert_eq!(drill["validity_interval"]["end"], "2027-05-30");
    assert_eq!(
        drill["steps"][2],
        json!({ "step": "Check order totals", "result": "passed",
                "finished_at": "2026-12-01T04:30Z" })
    );

    assert_eq!(
        record("runbook.md")["restore_order"],
        json!([{ "order": "1", "system": "AST-001" }, { "order": "2", "system": "AST-002" }])
    );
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
        ("no-interval", doc, "test_interval_days: 180\n", ""),
        ("negative", doc, "minutes: 240", "minutes: -1"),
        ("fraction", doc, "minutes: 240", "minutes: 1.5"),
        ("text", doc, "minutes: 240", "minutes: \"4h\""),
        ("zero-interval", doc, "days: 180", "days: 0"),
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
    assert_each_accepted(&[
        ("zero-loss", doc, "loss_minutes: 15", "loss_minutes: 0"),
        ("one-day", doc, "days: 180", "days: 1"),
    ]);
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
    let end = "  end: 2027-05-30\n";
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
        ("no-started", doc, "started: 2026-12-01T02:00Z\n", ""),
        ("no-ended", doc, "ended: 2026-12-01T04:30Z\n", ""),
        (
            "local-time",
            doc,
            "started: 2026-12-01T02:00Z",
            "started: 2026-12-01T02:00+02:00",
        ),
        (
            "date-only",
            doc,
            "ended: 2026-12-01T04:30Z",
            "ended: 2026-12-01",
        ),
        ("no-result", doc, "result: passed\n", ""),
        ("other-result", doc, "result: passed\n", "result: partial\n"),
        ("no-downtime", doc, "measured_downtime_minutes: 150\n", ""),
        ("no-data-loss", doc, "measured_data_loss_minutes: 10\n", ""),
        (
            "no-validity",
            doc,
            "validity_interval:\n  start: 2026-12-01\n  end: 2027-05-30\n",
            "",
        ),
        ("no-validity-end", doc, end, ""),
        ("no-validity-start", doc, "  start: 2026-12-01\n", ""),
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
    let step = "| Check order totals | passed | 2026-12-01T04:30Z |";
    assert_each_refused(&[
        (
            "failed-step",
            doc,
            step,
            "| Check order totals | failed | 2026-12-01T04:30Z |",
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
            "| | passed | 2026-12-01T04:30Z |",
        ),
        (
            "bad-finish",
            doc,
            step,
            "| Check order totals | passed | soon |",
        ),
    ]);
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
                "| Check order totals | passed | 2026-12-01T04:30Z |",
                "| Check order totals | not-run | |",
            );
            let text = fs::read_to_string(&drill).expect("drill");
            fs::write(&drill, format!("{text}\n{tail}")).expect("drill");
        })
    };
    // The only drill has failed, so the critical system is still reported, and
    // nothing else is.
    let kept = failed("failed-kept", actions);
    assert!(kept.success && !kept.findings.is_empty());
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

/// The checks reported against the critical system after `change`.
fn reported(label: &str, change: impl FnOnce(&Path)) -> Vec<&'static str> {
    let run = changed(label, change);
    [
        "critical-system-without-backup",
        "critical-system-without-passed-drill",
    ]
    .into_iter()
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

#[test]
fn a_critical_system_without_a_backup_or_passed_drill_is_reported() {
    assert_eq!(reported("complete", |_| {}), Vec::<&str>::new());
    assert_eq!(
        reported("no-backup", |spec| remove(spec, "backup.md")),
        ["critical-system-without-backup"]
    );
    assert_eq!(
        reported("no-drill", |spec| remove(spec, "drill.md")),
        ["critical-system-without-passed-drill"]
    );
    assert_eq!(
        reported("other-systems-drill", |spec| {
            replace(
                &spec.join("drill.md"),
                "example-kb/AST-001",
                "example-kb/AST-002",
            );
        }),
        ["critical-system-without-passed-drill"]
    );
    assert_eq!(
        reported("other-systems-backup", |spec| {
            replace(
                &spec.join("backup.md"),
                "example-kb/AST-001",
                "example-kb/AST-002",
            );
        }),
        ["critical-system-without-backup"]
    );
    // Only a critical system owes them.
    assert_eq!(
        reported("not-critical", |spec| {
            remove(spec, "backup.md");
            remove(spec, "drill.md");
            replace(
                &spec.join("asset.md"),
                "criticality: critical",
                "criticality: high",
            );
        }),
        Vec::<&str>::new()
    );
}

#[test]
fn a_restore_order_is_a_positive_number_and_a_system() {
    let doc = "runbook.md";
    let row = "| 2 | AST-002 |";
    assert_each_refused(&[
        ("zero", doc, row, "| 0 | AST-002 |"),
        ("words", doc, row, "| second | AST-002 |"),
        ("no-system", doc, row, "| 2 | |"),
    ]);
    // The section is optional.
    assert_each_accepted(&[(
        "no-order",
        doc,
        "\n## Restore Order\n",
        "\n## Order Notes\n",
    )]);
}

#[test]
fn a_dependency_cycle_is_reported() {
    let link = |spec: &Path, from: &str, to: &str| {
        replace(
            &spec.join(from),
            "object: migration\n",
            &format!("object: migration\nrelationships:\n  - {{type: depends_on, target: {to}}}\n"),
        );
    };
    let migrations = |spec: &Path| {
        for name in ["migration.md", "migration-without-invariants.md"] {
            fs::copy(fixtures().join("valid/spec").join(name), spec.join(name)).expect("copy");
        }
    };
    let cycles = |run: &Run| {
        run.findings
            .iter()
            .filter(|line| line.contains("cycl"))
            .count()
    };
    let chain = changed("chain", |spec| {
        migrations(spec);
        link(spec, "migration.md", "MIG-002");
    });
    assert_eq!(cycles(&chain), 0, "{}", chain.findings.join("\n"));
    let cycle = changed("cycle", |spec| {
        migrations(spec);
        link(spec, "migration.md", "MIG-002");
        link(spec, "migration-without-invariants.md", "MIG-001");
    });
    assert_eq!(cycles(&cycle), 1, "{}", cycle.findings.join("\n"));
}
