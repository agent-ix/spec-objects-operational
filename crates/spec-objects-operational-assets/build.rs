//! Generates the compile-time table of Dossier's operational module inputs.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let crate_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let checkout = crate_dir.join("../../");
    let mut assets = Vec::new();

    let module_root = checkout.join("spec_objects_operational");
    println!("cargo:rerun-if-changed={}", module_root.display());
    collect_files(&module_root, &module_root, &mut assets);

    let fixture_root = checkout.join("tests");
    println!("cargo:rerun-if-changed={}", fixture_root.display());
    collect_files(
        &fixture_root.join("fixtures/modules/spec-objects-operational-test-governance"),
        &checkout,
        &mut assets,
    );
    assets.push((
        PathBuf::from("tests/fixtures/recovery/spec/recovery_plan.md"),
        checkout.join("tests/fixtures/recovery/spec/recovery_plan.md"),
    ));
    assets.sort_by(|left, right| left.0.cmp(&right.0));
    assets.dedup_by(|left, right| left.0 == right.0);

    let mut generated = String::from("static ASSETS: &[Asset] = &[\n");
    for (path, source) in assets {
        let relative = path.to_string_lossy().replace('\\', "/");
        println!("cargo:rerun-if-changed={}", source.display());
        generated.push_str(&format!(
            "    Asset {{ path: {relative:?}, bytes: include_bytes!({:?}) }},\n",
            source
        ));
    }
    generated.push_str("];\n");

    let output = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("assets.rs");
    fs::write(output, generated).expect("write generated asset table");
}

fn collect_files(directory: &Path, root: &Path, assets: &mut Vec<(PathBuf, PathBuf)>) {
    let entries = fs::read_dir(directory).expect("read module asset directory");
    for entry in entries {
        let path = entry.expect("read module asset entry").path();
        if path.is_dir() {
            collect_files(&path, root, assets);
        } else if path.is_file() {
            let relative = path
                .strip_prefix(root)
                .expect("asset under source root")
                .to_owned();
            if relative != Path::new("schemas/GitCommitId.json")
                && relative != Path::new("skeletons/recovery_draft.md")
            {
                assets.push((relative, path));
            }
        }
    }
}
