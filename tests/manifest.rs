//! What Quire does with an edited copy of this module's manifest.
//!
//! - A `semantic` block carrying an unknown key is refused at load, naming
//!   the key; the unedited copy is the control.
//! - Without the `generalization` token in `semantic.mappings`, an
//!   interface's `specializes` relationship is refused as a feature the
//!   module does not declare; with it, the same document validates.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use ix_trace_rs::trace;
use support::{copy_tree, fixtures, module_args, quire, root, scratch};

const MAPPINGS: &str = "  mappings: [typed-table, sysml-fence, ocl-clause, generalization, relationships, record-sections]\n";

fn module() -> PathBuf {
    root().join("spec_objects_architecture")
}

fn manifest() -> String {
    fs::read_to_string(module().join("manifest.yaml")).expect("manifest.yaml")
}

/// A copy of the module payload, carrying `manifest`.
fn module_copy(name: &str, manifest: &str) -> PathBuf {
    let dir = scratch(name).join("spec_objects_architecture");
    copy_tree(&module(), &dir);
    fs::write(dir.join("manifest.yaml"), manifest).expect("write manifest");
    dir
}

/// `quire validate` of one document with the upstream modules and `module` in
/// place of this one.
fn validate(module: &Path, document: &Path) -> Output {
    let mut args = module_args();
    let own = args.len() - 1;
    args[own] = module.display().to_string();
    std::process::Command::new(quire())
        .arg("validate")
        .args(args)
        .arg(document)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()))
}

fn report(output: &Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// The valid corpus interface that declares a supertype by `specializes`.
fn specializing_interface() -> PathBuf {
    let path = fixtures().join("valid/spec/design/batch_scoring_engine.md");
    let text = fs::read_to_string(&path).expect("batch_scoring_engine.md");
    assert!(
        text.contains("type: \"specializes\""),
        "no specializes edge"
    );
    path
}

#[test]
#[trace("FR-003-AC-6")]
fn an_unknown_semantic_key_is_refused_naming_it() {
    let document = module().join("skeletons/queue.md");
    let control = module_copy("control", &manifest());
    let output = validate(&control, &document);
    assert!(
        output.status.success(),
        "the control does not load: {}",
        report(&output)
    );
    let from = "  legacy_forms: warning\n";
    assert!(manifest().contains(from));
    let copy = module_copy(
        "unknown-key",
        &manifest().replacen(from, &format!("{from}  foo: 1\n"), 1),
    );
    let output = validate(&copy, &document);
    let text = report(&output);
    assert!(!output.status.success(), "the unknown key loaded: {text}");
    assert!(
        text.contains("module load failed: semantic.unknown-key")
            && text.contains("unknown key(s) foo"),
        "{text}"
    );
}

/// Implements: FR-007-AC-10, FR-007-AC-12.
#[test]
fn the_generalization_mapping_lets_specializes_extract() {
    let document = specializing_interface();
    let declared = validate(&module(), &document);
    assert!(declared.status.success(), "{}", report(&declared));
    assert!(!report(&declared).contains("feature-not-extractable"));

    assert!(manifest().contains(MAPPINGS));
    let without = module_copy(
        "without-generalization",
        &manifest().replacen(MAPPINGS, &MAPPINGS.replace(" generalization,", ""), 1),
    );
    let refused = validate(&without, &document);
    let text = report(&refused);
    assert!(!refused.status.success(), "{text}");
    assert!(
        text.contains("semantic.feature-not-extractable")
            && text.contains("declares generalization"),
        "{text}"
    );
}
