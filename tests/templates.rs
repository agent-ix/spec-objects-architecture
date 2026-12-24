//! The shipped templates are valid documents of this module.
//!
//! - Each exported object type ships `templates/<type>.md`; `data_schema`,
//!   `queue` and `ui_component` also ship a `<type>.sysml.md` alternate.
//! - Each template validates alone with no error.
//! - The valid corpus holds each table template, so the strict corpus run
//!   validates it. Quire reports every `ocl` clause as carried unchecked, so
//!   the corpus carries the four clause-bearing templates with their clauses
//!   as checked `filament` clauses; each of them, as shipped, validates in the
//!   corpus with no other finding.
//! - Each `<type>.sysml.md` validates under `--strict` in place of its table
//!   form.

mod support;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use support::{copy_tree, corpus_findings, fixtures, module_args, quire, root, scratch, validate};

const CLAUSE_BEARING: [&str; 4] = [
    "binary_format",
    "external_contract",
    "extension_point",
    "rate_limit",
];
const ALTERNATES: [&str; 3] = ["data_schema", "queue", "ui_component"];
const UNCHECKED_CLAUSE: &str = "semantic.clause-language-unchecked";

/// The `data_schema` template's comment names its type by an `ix://` URI in
/// this module's own package. Quire reads it as a link and, in a corpus of
/// more than one document, reports it as a dangling reference; the corpus
/// copy names the namespace in words instead.
const DATA_SCHEMA_URI: (&str, &str) = (
    "ix://agent-ix/spec-objects-architecture/type/ArtifactRecord, so an",
    "the type namespace of spec-objects-architecture, so an",
);

fn template_dir() -> PathBuf {
    root().join("spec_objects_architecture/templates")
}

fn templates() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(template_dir())
        .expect("templates/")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The `semantic.exports` list of the manifest.
fn exports() -> Vec<String> {
    let manifest = fs::read_to_string(root().join("spec_objects_architecture/manifest.yaml"))
        .expect("manifest");
    manifest
        .lines()
        .skip_while(|line| line.trim() != "exports:")
        .skip(1)
        .take_while(|line| line.trim_start().starts_with("- "))
        .map(|line| line.trim_start()[2..].trim().to_string())
        .collect()
}

/// `text` with every ```` ```ocl ```` fence replaced by a
/// ```` ```filament ```` fence holding `true`.
fn ocl_as_filament(text: &str) -> String {
    let mut out = String::new();
    let mut in_ocl = false;
    for line in text.split_inclusive('\n') {
        if in_ocl {
            if line.trim_end() == "```" {
                out.push_str("```filament\ntrue\n```\n");
                in_ocl = false;
            }
        } else if line.trim_end() == "```ocl" {
            in_ocl = true;
        } else {
            out.push_str(line);
        }
    }
    out
}

/// Implements: FR-005-AC-1, FR-007-AC-1.
#[test]
fn every_exported_type_ships_a_template_and_the_alternates_are_the_field_bearing_types() {
    let names = templates();
    let tables: Vec<String> = names
        .iter()
        .filter(|name| !name.ends_with(".sysml.md"))
        .cloned()
        .collect();
    let mut expected: Vec<String> = exports().iter().map(|t| format!("{t}.md")).collect();
    expected.sort();
    assert_eq!(tables, expected);
    let alternates: Vec<String> = names
        .iter()
        .filter_map(|name| name.strip_suffix(".sysml.md").map(str::to_string))
        .collect();
    assert_eq!(alternates, ALTERNATES);
}

/// Implements: FR-005-AC-1, FR-007-AC-7, FR-012-AC-15.
#[test]
fn every_template_validates_alone_with_no_error() {
    let own = root().join("spec_objects_architecture");
    let mut failures = Vec::new();
    for name in templates() {
        let path = template_dir().join(&name);
        let mut runs = vec![module_args()];
        if name == "part.md" {
            // The part template also validates against this module alone.
            runs.push(vec!["--module".into(), own.display().to_string()]);
        }
        for modules in runs {
            let output = Command::new(quire())
                .arg("validate")
                .args(&modules)
                .arg(&path)
                .output()
                .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
            let shown = path.display().to_string();
            let text = format!(
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            let errors: Vec<&str> = text
                .lines()
                .filter(|line| line.contains(&shown) && !line.starts_with("warning:"))
                .collect();
            if !output.status.success() || !errors.is_empty() {
                failures.push(format!("{name}:\n  {}", errors.join("\n  ")));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements: FR-005-AC-1, FR-007-AC-7.
#[test]
fn the_valid_corpus_holds_each_table_template() {
    for kind in exports() {
        let shipped =
            fs::read_to_string(template_dir().join(format!("{kind}.md"))).expect("template");
        let corpus = fs::read_to_string(fixtures().join("valid/spec").join(format!("{kind}.md")))
            .unwrap_or_else(|e| panic!("valid/spec/{kind}.md: {e}"));
        let expected = if CLAUSE_BEARING.contains(&kind.as_str()) {
            assert!(shipped.contains("```ocl\n"), "{kind} carries no ocl clause");
            ocl_as_filament(&shipped)
        } else if kind == "data_schema" {
            assert!(shipped.contains(DATA_SCHEMA_URI.0), "{kind}");
            shipped.replace(DATA_SCHEMA_URI.0, DATA_SCHEMA_URI.1)
        } else {
            shipped
        };
        assert!(
            corpus == expected,
            "valid/spec/{kind}.md differs from the template"
        );
    }
}

/// Implements: FR-005-AC-1.
#[test]
fn each_clause_bearing_template_validates_in_the_corpus_with_its_clauses_unchecked() {
    let mut failures = Vec::new();
    for kind in CLAUSE_BEARING {
        let corpus = scratch(&format!("template-{kind}"));
        copy_tree(&fixtures().join("valid"), &corpus);
        fs::copy(
            template_dir().join(format!("{kind}.md")),
            corpus.join("spec").join(format!("{kind}.md")),
        )
        .expect("swap in the template");
        let findings = corpus_findings(&validate(&corpus).lines, &corpus);
        let unchecked = findings
            .iter()
            .filter(|line| line.contains(UNCHECKED_CLAUSE))
            .count();
        let other: Vec<&String> = findings
            .iter()
            .filter(|line| !line.contains(UNCHECKED_CLAUSE))
            .collect();
        if unchecked == 0 || !other.is_empty() {
            failures.push(format!("{kind}: {unchecked} unchecked\n  {other:?}"));
        }
        let _ = fs::remove_dir_all(&corpus);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements: FR-005-AC-2.
#[test]
fn each_sysml_template_validates_in_place_of_its_table_form() {
    let mut failures = Vec::new();
    for kind in ALTERNATES {
        let corpus = scratch(&format!("sysml-{kind}"));
        copy_tree(&fixtures().join("valid"), &corpus);
        fs::copy(
            template_dir().join(format!("{kind}.sysml.md")),
            corpus.join("spec").join(format!("{kind}.md")),
        )
        .expect("swap in the sysml template");
        let findings = corpus_findings(&validate(&corpus).lines, &corpus);
        if !findings.is_empty() {
            failures.push(format!("{kind}.sysml.md:\n  {}", findings.join("\n  ")));
        }
        let _ = fs::remove_dir_all(&corpus);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
