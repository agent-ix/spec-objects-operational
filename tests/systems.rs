//! The systems that service targets, deployments, settings and alerts are for
//! (FR-015, FR-016), and the backup of a key (FR-011).
//!
//! The corpus is the recovery corpus with `tests/fixtures/systems` and the
//! service-level records of the valid corpus beside it. Each case changes a copy.

mod support;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use support::{add_links, copy_tree, corpus_findings, fixtures, module_args, quire, root, scratch};

/// Each record that names a running system, and its verb.
const RECORDS: [(&str, &str); 4] = [
    ("sli.md", "measures"),
    ("slo.md", "constrains"),
    ("deployment.md", "deploys"),
    ("configuration.md", "configures"),
];

const SYSTEM: &str = "AST-001";
const REPOSITORY: &str = "AST-013";
const DATASET: &str = "AST-014";

fn stand_in(name: &str) -> String {
    fixtures()
        .join("modules")
        .join(format!("spec-objects-operational-test-{name}"))
        .display()
        .to_string()
}

fn corpus(label: &str) -> PathBuf {
    // Tests run together and reuse labels, so each copy has its own number.
    static COPIES: AtomicUsize = AtomicUsize::new(0);
    let copy = COPIES.fetch_add(1, Ordering::Relaxed);
    let dir = scratch(&format!("systems-{label}-{copy}"));
    copy_tree(&fixtures().join("recovery"), &dir);
    copy_tree(&fixtures().join("systems"), &dir);
    for document in [
        "sli",
        "slo",
        "deployment",
        "configuration",
        "alert",
        "incident",
    ] {
        let path = format!("spec/{document}.md");
        fs::copy(fixtures().join("valid").join(&path), dir.join(&path)).expect("copy");
    }
    write_stub(&dir.join("spec"), "END-001", "test_endpoint");
    dir
}

/// A record whose type the stand-ins declare and ask nothing more of.
fn write_stub(spec: &Path, id: &str, object: &str) {
    fs::write(
        spec.join(format!("{id}.md")),
        format!("---\nid: {id}\ntitle: \"{id}\"\ntype: {object}\nobject: {object}\n---\n# {id}\n"),
    )
    .expect("write record");
}

struct Run {
    success: bool,
    findings: Vec<String>,
}

impl Run {
    #[track_caller]
    fn assert_clean(&self) {
        assert!(self.success, "{}", self.findings.join("\n"));
        assert_eq!(self.findings, [""; 0]);
    }

    /// The findings are exactly one on each `(document, check)`.
    #[track_caller]
    fn assert_only(&self, expected: &[(&str, &str)]) {
        let mut open = self.findings.clone();
        for (document, check) in expected {
            let found = open.iter().position(|line| {
                line.contains(&format!("/{document}: ")) && line.ends_with(&format!("[{check}]"))
            });
            match found {
                Some(index) => drop(open.remove(index)),
                None => panic!("no {check} on {document}: {}", self.findings.join("\n")),
            }
        }
        assert_eq!(open, [""; 0]);
    }
}

fn validate(label: &str, flags: &[&str], change: impl FnOnce(&Path)) -> Run {
    let dir = corpus(label);
    change(&dir.join("spec"));
    let output = Command::new(quire())
        .args(["validate", "--okf"])
        .args(flags)
        .args(module_args())
        .args(["--module", &stand_in("links")])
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
    let findings = corpus_findings(&lines, &dir);
    let _ = fs::remove_dir_all(&dir);
    Run {
        success: output.status.success(),
        findings,
    }
}

/// Strict validation of a copy that `change` has edited.
fn strict(label: &str, change: impl FnOnce(&Path)) -> Run {
    validate(label, &["--strict"], change)
}

/// Replace `from`, which must be present, so that no case passes unchanged.
fn replace(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).expect("fixture");
    assert!(text.contains(from), "{}: no {from:?}", path.display());
    fs::write(path, text.replacen(from, to, 1)).expect("write fixture");
}

/// Link each record of `RECORDS` to every one of `targets`.
fn link_records(spec: &Path, targets: &[&str]) {
    for (document, verb) in RECORDS {
        let links: Vec<_> = targets.iter().map(|target| (verb, *target)).collect();
        add_links(&spec.join(document), &links);
    }
}

#[trace("FR-015-AC-1")]
#[test]
fn a_record_names_a_system_that_runs() {
    for kind in [
        "system",
        "service",
        "hardware",
        "endpoint",
        "environment",
        "supplier-service",
    ] {
        strict(kind, |spec| {
            replace(
                &spec.join("asset.md"),
                "asset_kind: system",
                &format!("asset_kind: {kind}"),
            );
            link_records(spec, &[SYSTEM]);
        })
        .assert_clean();
    }
}

#[trace("FR-015-AC-2")]
#[test]
fn a_record_that_names_an_asset_that_does_not_run_is_refused() {
    let records = RECORDS.map(|(document, _)| (document, "asset-does-not-run"));
    for target in [REPOSITORY, DATASET] {
        for flags in [&[][..], &["--strict"]] {
            let run = validate(target, flags, |spec| link_records(spec, &[target]));
            assert!(!run.success);
            run.assert_only(&records);
        }
    }
    // A kind that nothing declares is not taken for one that runs.
    let run = strict("unknown-kind", |spec| {
        replace(
            &spec.join("storage.md"),
            "asset_kind: service",
            "asset_kind: notebook",
        );
        link_records(spec, &["AST-011"]);
    });
    assert!(!run.success);
    run.assert_only(&records);
}

#[trace("FR-015-AC-3")]
#[test]
fn a_link_to_an_endpoint_is_as_before() {
    strict("endpoint", |spec| link_records(spec, &["END-001"])).assert_clean();
    strict("endpoint-and-system", |spec| {
        link_records(spec, &["END-001", SYSTEM]);
    })
    .assert_clean();
    // The endpoint does not hide the repository beside it.
    let run = strict("endpoint-and-repository", |spec| {
        link_records(spec, &["END-001", REPOSITORY]);
    });
    assert!(!run.success);
    run.assert_only(&RECORDS.map(|(document, _)| (document, "asset-does-not-run")));
}

#[trace("FR-015-AC-5")]
#[test]
fn an_asset_that_runs_does_not_hide_one_that_does_not() {
    for (document, verb) in RECORDS {
        let run = validate(verb, &[], |spec| {
            add_links(&spec.join(document), &[(verb, SYSTEM), (verb, DATASET)]);
        });
        assert!(!run.success, "{verb}");
        run.assert_only(&[(document, "asset-does-not-run")]);
        let finding = &run.findings[0];
        assert!(
            finding.contains(DATASET) && finding.contains("'dataset'"),
            "{finding}"
        );
        assert!(!finding.contains(SYSTEM), "{finding}");
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(["-c", "user.name=Fixture"])
        .args(["-c", "user.email=fixture@example.invalid"])
        .args(args)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// Every record that one path query from `seed` reaches.
fn reached(label: &str, seed: &str, change: impl FnOnce(&Path)) -> BTreeSet<String> {
    let dir = corpus(label);
    change(&dir.join("spec"));
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "--force", "--all"]);
    git(&dir, &["commit", "-q", "-m", "corpus"]);
    let revision = git(&dir, &["rev-parse", "HEAD"]);
    // Each step may be skipped, so one request follows every link of the system.
    let steps: Vec<Value> = [
        ("measured_by", "sli"),
        ("constrained_by", "slo"),
        ("deployed_by", "deployment"),
        ("configured_by", "configuration"),
        ("backed_up_by", "backup"),
        ("recovery_target", "recovery_target"),
    ]
    .iter()
    .map(|(family, reached)| {
        json!({
            "name": family,
            "family": format!("example-org/system-questions:{family}"),
            "direction": "reverse",
            "from_types": ["governed_asset"],
            "to_types": [reached],
            "repeat": {"min": 0, "max": 1},
            "where": []
        })
    })
    .collect();
    let request = json!({
        "schema": "quire.path-query/v1",
        "policy": {"id": "system-in-operation", "version": "1"},
        "members": [{"repo": "example-org/example-kb", "revision": revision, "coverage": "complete"}],
        "scope": "fixture",
        "as_of": "2026-12-31T00:00:00Z",
        "seeds": [format!("ix://example-org/example-kb/{seed}")],
        "steps": steps,
        "limits": {"max_depth": 1, "max_paths": 100, "max_work": 10_000}
    });
    let file = dir.join("request.json");
    fs::write(&file, request.to_string()).expect("write request");
    // A policy names every family of the loaded modules, so the query runs
    // beside the stand-ins alone.
    let output = Command::new(quire())
        .args(["relations", "--json", "--strict", "--path-query"])
        .arg(&file)
        .args(["--module", &stand_in("governance")])
        .args(["--module", &stand_in("queries")])
        .arg("--module")
        .arg(root().join("spec_objects_operational"))
        .arg("--repo")
        .arg(format!("example-org/example-kb={}", dir.display()))
        .output()
        .expect("run quire relations");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
    let report: Value = serde_json::from_slice(&output.stdout).expect("report");
    assert_eq!(report["gaps"], json!([]), "{report}");
    report["paths"]
        .as_array()
        .expect("paths")
        .iter()
        .filter_map(|path| path["hops"].as_array()?.last())
        .filter_map(|hop| hop["reached"].as_str()?.rsplit('/').next())
        .map(str::to_string)
        .collect()
}

#[trace("FR-015-AC-4")]
#[test]
fn one_query_from_a_system_returns_what_runs_it() {
    let link = |spec: &Path| link_records(spec, &[SYSTEM]);
    let all = [
        "BKP-001", "CFG-001", "DEP-001", "RTG-001", "SLI-001", "SLO-001",
    ];
    assert_eq!(
        reached("query", SYSTEM, link),
        BTreeSet::from(all.map(String::from))
    );
    // Without the new links the same query finds the recovery records only.
    assert_eq!(
        reached("query-before", SYSTEM, |_| {}),
        BTreeSet::from(["BKP-001", "RTG-001"].map(String::from))
    );
}

#[trace("FR-016-AC-1", "FR-016-AC-4")]
#[test]
fn an_alert_names_who_gets_it_and_what_it_is_about() {
    for recipient in ["PRN-001", "POS-001", "TEAM-001", "UNT-001"] {
        strict(recipient, |spec| {
            write_stub(spec, "POS-001", "position");
            let alert = spec.join("alert.md");
            replace(
                &alert,
                "example-kb/PRN-001",
                &format!("example-kb/{recipient}"),
            );
            add_links(
                &alert,
                &[
                    ("references", SYSTEM),
                    ("references", "RUN-001"),
                    ("references", "SLO-001"),
                    ("references", "SLI-001"),
                    ("escalates_to", "INC-001"),
                ],
            );
        })
        .assert_clean();
    }
}

const RECIPIENT: &str =
    "\nrelationships:\n  - {type: escalates_to, target: \"ix://example-org/example-kb/PRN-001\"}";

#[trace("FR-016-AC-2")]
#[test]
fn an_alert_that_nobody_gets_is_reported_and_stays_valid() {
    let nobody = |spec: &Path| replace(&spec.join("alert.md"), RECIPIENT, "");
    // An incident is what the alert becomes, not somebody who gets it.
    let incident = |spec: &Path| {
        nobody(spec);
        add_links(&spec.join("alert.md"), &[("escalates_to", "INC-001")]);
    };
    for change in [&nobody as &dyn Fn(&Path), &incident] {
        let run = validate("nobody", &[], change);
        assert!(run.success, "{}", run.findings.join("\n"));
        run.assert_only(&[("alert.md", "alert-without-recipient")]);
        assert!(run.findings[0].starts_with("warning:"));
        let run = strict("nobody-strict", change);
        assert!(!run.success);
        run.assert_only(&[("alert.md", "alert-without-recipient")]);
    }
}

#[trace("FR-016-AC-3")]
#[test]
fn an_alert_that_names_another_type_is_refused() {
    for link in [
        ("escalates_to", SYSTEM),
        ("escalates_to", "RUN-001"),
        ("references", "PRN-001"),
        ("references", "BKP-001"),
    ] {
        let run = strict("wrong-type", |spec| {
            add_links(&spec.join("alert.md"), &[link]);
        });
        assert!(!run.success, "{link:?}");
        run.assert_only(&[("alert.md", "disallowed-edge-target")]);
    }
}

#[trace("FR-011-AC-11")]
#[test]
fn a_backup_names_its_key_and_where_it_is_kept() {
    // The corpus already holds a backup of the key, kept in another place.
    strict("key", |spec| {
        add_links(
            &spec.join("backup.md"),
            &[("unlocked_by", "KEY-001"), ("kept_at", "AST-011")],
        );
    })
    .assert_clean();
    for link in [
        ("unlocked_by", SYSTEM),
        ("kept_at", "KEY-001"),
        ("backs_up", "KEY-001"),
    ] {
        let run = strict("wrong-key-link", |spec| {
            add_links(&spec.join("backup.md"), &[link]);
        });
        assert!(
            !run.success && run.findings.iter().any(|line| line.contains("backup.md")),
            "{link:?}: {}",
            run.findings.join("\n")
        );
    }
}

#[trace("FR-011-AC-12")]
#[test]
fn the_backup_of_a_key_is_no_backup_of_the_system() {
    // The critical system has no backup; the one of its key is still there.
    let run = strict("only-the-key", |spec| {
        fs::remove_file(spec.join("backup.md")).expect("remove backup");
        replace(
            &spec.join("drill.md"),
            "example-kb/BKP-001",
            "example-kb/BKP-002",
        );
    });
    assert!(!run.success);
    run.assert_only(&[
        ("asset.md", "critical-system-without-backup"),
        ("drill.md", "drill-of-another-system"),
    ]);
}

#[trace("FR-011-AC-14")]
#[test]
fn a_backup_kept_where_its_key_is_backed_up_is_reported() {
    // `backup-key.md` is the backup of KEY-001, kept at AST-012.
    let kept =
        |links: &[(&str, &str)]| strict("kept", |spec| add_links(&spec.join("backup.md"), links));
    let key = ("unlocked_by", "KEY-001");
    for links in [
        &[key, ("kept_at", "AST-012")][..],
        &[key, ("kept_at", "AST-011"), ("kept_at", "AST-012")],
    ] {
        let run = kept(links);
        assert!(!run.success);
        run.assert_only(&[("backup.md", "backup-beside-its-key")]);
        assert!(run.findings[0].starts_with("warning:"));
        for named in ["BKP-002", "AST-012"] {
            assert!(run.findings[0].contains(named), "{}", run.findings[0]);
        }
    }
    // A second backup of the key, kept elsewhere, does not change that.
    let run = strict("key-elsewhere-too", |spec| {
        let second = spec.join("backup-key-elsewhere.md");
        fs::copy(spec.join("backup-key.md"), &second).expect("copy");
        replace(&second, "id: BKP-002", "id: BKP-003");
        replace(&second, "example-kb/AST-012", "example-kb/AST-011");
        add_links(&spec.join("backup.md"), &[key, ("kept_at", "AST-012")]);
    });
    run.assert_only(&[("backup.md", "backup-beside-its-key")]);
    // A backup that does not say where it is or which key it needs shares nothing.
    for links in [
        &[key, ("kept_at", "AST-011")][..],
        &[key],
        &[("kept_at", "AST-012")],
    ] {
        kept(links).assert_clean();
    }
    strict("key-place-not-stated", |spec| {
        replace(
            &spec.join("backup-key.md"),
            "\n  - {type: kept_at, target: \"ix://example-org/example-kb/AST-012\"}",
            "",
        );
        add_links(&spec.join("backup.md"), &[key, ("kept_at", "AST-012")]);
    })
    .assert_clean();
}
