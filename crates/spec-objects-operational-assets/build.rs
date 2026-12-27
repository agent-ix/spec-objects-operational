//! Generates the compile-time table of Dossier's operational module inputs.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let crate_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let checkout = crate_dir.join("../../");
    let mut paths = Vec::new();

    for directory in [
        "spec_objects_operational",
        "tests/fixtures/modules/spec-objects-operational-test-governance",
    ] {
        let source = checkout.join(directory);
        println!("cargo:rerun-if-changed={}", source.display());
        collect_files(&source, &checkout, &mut paths);
    }
    paths.push(PathBuf::from("tests/fixtures/recovery/spec/recovery_plan.md"));
    paths.sort();
    paths.dedup();

    let mut generated = String::from("static ASSETS: &[Asset] = &[\n");
    for path in paths {
        let relative = path.to_string_lossy().replace('\\', "/");
        let source = checkout.join(&path);
        println!("cargo:rerun-if-changed={}", source.display());
        generated.push_str(&format!(
            "    Asset {{ path: {relative:?}, bytes: include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../{relative}\")) }},\n"
        ));
    }
    generated.push_str("];\n");

    let output = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("assets.rs");
    fs::write(output, generated).expect("write generated asset table");
}

fn collect_files(directory: &Path, root: &Path, paths: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory).expect("read module asset directory");
    for entry in entries {
        let path = entry.expect("read module asset entry").path();
        if path.is_dir() {
            collect_files(&path, root, paths);
        } else if path.is_file() {
            let relative = path
                .strip_prefix(root)
                .expect("asset under checkout root")
                .to_owned();
            if relative != Path::new("spec_objects_operational/schemas/GitCommitId.json")
                && relative != Path::new("spec_objects_operational/skeletons/recovery_draft.md")
            {
                paths.push(relative);
            }
        }
    }
}
