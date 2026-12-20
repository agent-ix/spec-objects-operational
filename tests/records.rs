//! What Quire extracts from the valid corpus: typed fields resolved in the
//! bundle, availability per object type, the table and `sysml` forms, the
//! measurement and occurrence rows, and the optional sections.

mod support;

use serde_json::{Value, json};
use support::{extract_semantic, fixtures};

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
const DECLARATIONS: [(&str, &str); 20] = [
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

/// The availability state of one kind of declaration in a complete document.
fn expected_state(object_type: &str, kind: &str) -> &'static str {
    let available = match kind {
        "fields" => !matches!(object_type, "alert" | "runbook" | "maintenance_plan"),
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
        if document.contains("-without-") {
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
