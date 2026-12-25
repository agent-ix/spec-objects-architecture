//! What Quire does with an edited copy of this module's manifest.
//!
//! - A `semantic` block carrying an unknown key is refused at load, naming
//!   the key; the unedited copy is the control.
//! - Without the `generalization` token in `semantic.mappings`, an
//!   interface's `specializes` relationship is refused as a feature the
//!   module does not declare; with it, the same document validates.
//! - With only the module named, Quire loads the modules `depends_on` lists
//!   and every link target resolves except those of a module that depends on
//!   this one.

mod support;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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
    Command::new(quire())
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

const DEPENDS_ON: &str = "depends_on:\n\
- name: spec-artifacts-iso\n  version_range: ^0.3.0\n\
- name: spec-artifacts-process\n  version_range: ^0.3.0\n\
- name: spec-objects-business\n  version_range: ^0.12.0\n\
semantic:\n";

/// Link targets declared by `spec-objects-security`, which depends on this
/// module.
const CO_INSTALLED: [&str; 6] = [
    "auth_flow",
    "class_reclassification",
    "data_classification",
    "permission",
    "role",
    "trust_boundary",
];

/// The lines `quire relations` prints with `modules` named. Quire loads what
/// their `depends_on` lists from the installed upstream modules, and nothing
/// else from there.
fn relations(modules: &[PathBuf]) -> Output {
    let repo = scratch("depends-on");
    fs::create_dir_all(repo.join("spec")).expect("create spec");
    let mut command = Command::new(quire());
    command.arg("relations");
    for module in modules {
        command.arg("--module").arg(module);
    }
    command
        .arg("--scope")
        .arg(&repo)
        .env("IX_FILAMENT_MODULES_PATH", installed())
        .env_remove("IX_SCHEMA_PATH")
        .env("HOME", &repo)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()))
}

fn installed() -> PathBuf {
    env::var_os("MODULES_DIR").map_or_else(
        || root().join("tools/node_modules/@agent-ix"),
        PathBuf::from,
    )
}

/// The load findings about this module's own declarations.
fn own_findings(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.starts_with("Unknown"))
        .filter(|line| line.contains("module 'spec-objects-architecture' "))
        .collect()
}

#[test]
#[trace("FR-003-AC-10")]
fn the_declared_dependencies_load_the_module() {
    // The exit status is not read here: without `spec-objects-security` the
    // engine drops the relations that read its record keys.
    let text = report(&relations(&[module()]));
    let own = own_findings(&text);
    let edges: Vec<&&str> = own
        .iter()
        .filter(|line| line.starts_with("UnknownEdgeType"))
        .collect();
    assert!(edges.is_empty(), "unknown edge types: {edges:#?}");
    let unresolved: BTreeSet<&str> = own
        .iter()
        .filter_map(|line| line.split("references role '").nth(1)?.split('\'').next())
        .collect();
    assert_eq!(unresolved, BTreeSet::from(CO_INSTALLED), "{text}");

    let output = relations(&[module(), installed().join("spec-objects-security")]);
    let text = report(&output);
    assert!(output.status.success(), "{text}");
    assert_eq!(own_findings(&text), Vec::<&str>::new());

    assert!(
        manifest().contains(DEPENDS_ON),
        "depends_on is not the three declared modules"
    );
}

/// The one type of this module that another module's risk, control or incident
/// can name through the `assessable` role.
#[test]
#[trace("FR-018-AC-1")]
fn only_a_part_can_be_assessed() {
    let manifest = fs::read_to_string(root().join("spec_objects_architecture/manifest.yaml"))
        .expect("manifest.yaml");
    assert!(
        manifest.contains("\n  assessable: { description: "),
        "the role"
    );
    let carriers: Vec<&str> = manifest
        .split("\n- name: ")
        .skip(1)
        .filter(|entry| {
            entry
                .lines()
                .any(|line| line.starts_with("  roles: ") && line.contains("assessable"))
        })
        .filter_map(|entry| entry.lines().next())
        .collect();
    assert_eq!(carriers, ["part"]);
}
