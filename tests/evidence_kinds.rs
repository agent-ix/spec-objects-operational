//! FR-010: the evidence that the records of this module show.

mod support;

use std::fs;

use ix_trace_rs::trace;
use support::root;

const INCIDENT: &str = r"  provides:
    incident-report:
      what_happened: timeline
      notice: notices
      recovery: recovery
";

const DRILL: &str = r"  provides:
    recovery-drill:
      plan: {link: follows}
      backup_check: {link: restores_from}
      timed_restore: {field: result, is: [passed]}
      lessons: corrective_actions
";

const TYPES: [(&str, &str); 2] = [("incident", INCIDENT), ("recovery_drill", DRILL)];

/// The manifest lines of one type.
fn entry(name: &str) -> String {
    let manifest =
        fs::read_to_string(root().join("spec_objects_operational/manifest.yaml")).unwrap();
    let mut lines = manifest
        .lines()
        .skip_while(|line| line.trim_start() != format!("- name: {name}"));
    let first = lines.next().expect("the type");
    let indent = first.len() - first.trim_start().len();
    let rest = lines
        .take_while(|line| line.trim().is_empty() || line.len() - line.trim_start().len() > indent);
    rest.map(|line| format!("{line}\n")).collect()
}

#[trace("FR-010-AC-1", "FR-012-AC-2")]
#[test]
fn the_types_say_where_their_records_hold_each_fact() {
    let manifest =
        fs::read_to_string(root().join("spec_objects_operational/manifest.yaml")).unwrap();
    for (name, provides) in TYPES {
        assert!(entry(name).contains(provides), "{name}");
    }
    let declared = manifest.lines().filter(|line| line.trim() == "provides:");
    assert_eq!(declared.count(), TYPES.len());
}

#[trace("FR-010-AC-2", "FR-012-AC-2")]
#[test]
fn each_place_is_a_field_or_a_link_of_the_type() {
    for (name, provides) in TYPES {
        let entry = entry(name);
        let declares = |section: &str, key: &str| {
            let from = entry.find(&format!(" {section}:\n")).expect("the section");
            entry[from..]
                .lines()
                .any(|line| line.trim_start().starts_with(&format!("{key}:")))
        };
        for line in provides.lines().skip(2) {
            let (_, place) = line.split_once(": ").expect("a fact and its place");
            let word = |after: &str| {
                let rest = place.split_once(after).map(|(_, rest)| rest)?;
                rest.split([',', '}']).next()
            };
            let (section, key) = match (word("link: "), word("field: ")) {
                (Some(link), _) => ("allowed_links", link),
                (None, field) => ("match", field.unwrap_or(place)),
            };
            assert!(declares(section, key), "{name}: {line}");
        }
    }
}

#[trace("FR-012-AC-1")]
#[test]
fn the_recovery_drill_kind_names_its_four_facts() {
    let manifest =
        fs::read_to_string(root().join("spec_objects_operational/manifest.yaml")).unwrap();
    let kind = manifest
        .split("\nevidence_kinds:\n")
        .nth(1)
        .expect("evidence_kinds");
    let lines: Vec<_> = kind
        .lines()
        .take_while(|line| line.starts_with(' '))
        .collect();
    assert_eq!(lines[0], "  recovery-drill:");
    let facts: Vec<_> = lines
        .iter()
        .filter_map(|line| line.strip_prefix("      "))
        .filter_map(|line| line.split_once(':').map(|(fact, _)| fact))
        .collect();
    assert_eq!(facts, ["plan", "backup_check", "timed_restore", "lessons"]);
}
