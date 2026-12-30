// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Checks the embedded operational input set.

use spec_objects_operational_assets::assets;

#[test]
fn embeds_only_dossier_inputs_at_stable_paths_with_exact_source_bytes() {
    let files = assets();
    assert_eq!(files.len(), 110);
    assert!(files.windows(2).all(|pair| pair[0].path < pair[1].path));
    assert!(files.iter().any(|asset| asset.path == "schemas/Alert.json"));
    assert!(
        files
            .iter()
            .all(|asset| !asset.path.starts_with("spec_objects_operational/"))
    );
    assert!(
        files
            .iter()
            .all(|asset| asset.path != "templates/recovery_draft.md")
    );

    for (path, source) in [
        (
            "manifest.yaml",
            include_bytes!("../../../spec_objects_operational/manifest.yaml").as_slice(),
        ),
        (
            "schemas/GitCommitId.json",
            include_bytes!("../../../spec_objects_operational/schemas/GitCommitId.json").as_slice(),
        ),
        (
            "tests/fixtures/modules/spec-objects-operational-test-governance/manifest.yaml",
            include_bytes!(
                "../../../tests/fixtures/modules/spec-objects-operational-test-governance/manifest.yaml"
            )
            .as_slice(),
        ),
        (
            "tests/fixtures/recovery/spec/recovery_plan.md",
            include_bytes!("../../../tests/fixtures/recovery/spec/recovery_plan.md").as_slice(),
        ),
    ] {
        let asset = files
            .iter()
            .find(|asset| asset.path == path)
            .expect("Dossier input is embedded");
        assert_eq!(asset.bytes, source);
    }
}
