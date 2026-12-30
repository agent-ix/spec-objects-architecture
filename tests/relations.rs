//! The relations this module declares, as `quire relations --json` reports
//! them over the valid corpus, and the opt-in and tunable checks that only a
//! `--severity` override shows.
//!
//! `quire relations` resolves the dependencies of a loaded module from the
//! installed-module path, so each run gets a scratch directory linking every
//! module by its manifest name.

mod support;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{copy_tree, corpus_findings, fixtures, quire, root, scratch, validate};

const MEMBER: &str = "example-org/example-kb";

/// Every module directory `--module` loads, keyed by its manifest name.
fn modules() -> Vec<(String, PathBuf)> {
    let dir = env::var_os("MODULES_DIR").map_or_else(
        || root().join("tools/node_modules/@agent-ix"),
        PathBuf::from,
    );
    let mut out: Vec<(String, PathBuf)> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", dir.display()))
        .map(|entry| entry.expect("module entry").path())
        .filter_map(|path| {
            let name = path.file_name()?.to_string_lossy().into_owned();
            (name.starts_with("spec-") && name != "spec-objects-architecture")
                .then_some((name, path))
        })
        .collect();
    out.sort();
    out.push((
        "spec-objects-architecture".into(),
        root().join("spec_objects_architecture"),
    ));
    out
}

/// Run `quire relations --json <extra>` over the members.
fn run_report(members: &[(&str, &Path)], extra: &[&str]) -> Output {
    static RUNS: AtomicUsize = AtomicUsize::new(0);
    let links = scratch(&format!(
        "module-links-{}",
        RUNS.fetch_add(1, Ordering::Relaxed)
    ));
    let mut command = Command::new(quire());
    command.arg("relations").arg("--json").args(extra);
    for (name, path) in modules() {
        std::os::unix::fs::symlink(&path, links.join(&name)).expect("link module");
        command.arg("--module").arg(&path);
    }
    for (repo, dir) in members {
        command
            .arg("--repo")
            .arg(format!("{repo}={}", dir.display()));
    }
    let output = command
        .env("IX_FILAMENT_MODULES_PATH", &links)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let _ = fs::remove_dir_all(&links);
    output
}

fn successful_report(output: Output) -> Value {
    assert!(
        output.status.success(),
        "quire relations failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("quire relations prints JSON")
}

fn report(members: &[(&str, &Path)], extra: &[&str]) -> Value {
    successful_report(run_report(members, extra))
}

fn valid() -> PathBuf {
    fixtures().join("valid")
}

fn relations(corpus: &Path) -> Value {
    report(&[(MEMBER, corpus)], &[])
}

fn rows<'a>(report: &'a Value, relation: &str) -> &'a Vec<Value> {
    report["relations"]
        .as_array()
        .expect("relations")
        .iter()
        .find(|entry| entry["name"] == json!(relation))
        .unwrap_or_else(|| panic!("no relation {relation}"))["rows"]
        .as_array()
        .expect("rows")
}

/// The row of `relation` whose document is `id`.
fn row<'a>(report: &'a Value, relation: &str, id: &str) -> &'a Value {
    rows(report, relation)
        .iter()
        .find(|row| row["document"]["id"] == json!(id))
        .unwrap_or_else(|| panic!("no {relation} row for {id}"))
}

/// `(id, archetype)` of each linked document of a row.
fn linked(row: &Value) -> Vec<(String, String)> {
    row["linked"]
        .as_array()
        .expect("linked")
        .iter()
        .map(|entry| {
            (
                entry["id"].as_str().expect("id").to_string(),
                entry["archetype"].as_str().expect("archetype").to_string(),
            )
        })
        .collect()
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.to_string(), b.to_string())
}

fn one(id: &str, archetype: &str) -> Vec<(String, String)> {
    vec![pair(id, archetype)]
}

fn pairs(report: &Value, relation: &str) -> BTreeSet<(String, String)> {
    rows(report, relation)
        .iter()
        .flat_map(|row| {
            let id = row["document"]["id"].as_str().expect("id").to_string();
            linked(row)
                .into_iter()
                .map(move |(other, _)| (id.clone(), other))
        })
        .collect()
}

#[test]
#[trace("FR-017-AC-1")]
fn field_lineage_clinical_report_retains_its_classified_diagnosis_source() {
    let report = relations(&valid());
    let diagnosis = row(&report, "data-field-classification", "FIELD-DIAGNOSIS");
    assert_eq!(linked(diagnosis), one("CLASS-PHI", "data_classification"));
    assert_eq!(
        diagnosis["linked"][0]["record"]["regulatedCategories"],
        json!(["health"])
    );
    let rename = row(&report, "field-mapping-source", "MAP-REPORT");
    assert_eq!(linked(rename), one("FIELD-DIAGNOSIS", "data_field"));
    assert_eq!(
        rename["document"]["record"],
        json!({"kind": "transform", "operation": "Rename case.diagnosis to report.finding"})
    );
    assert_eq!(
        linked(row(&report, "field-mapping-target", "MAP-REPORT")),
        one("FIELD-REPORT", "data_field")
    );
    for relation in [
        "data-field-classification",
        "field-mapping-reclassification",
    ] {
        let id = if relation == "data-field-classification" {
            "FIELD-REPORT"
        } else {
            "MAP-REPORT"
        };
        let uncovered = row(&report, relation, id);
        assert_eq!(uncovered["state"], "uncovered", "{relation}");
        assert_eq!(uncovered["linked"], json!([]), "{relation}");
    }
    for (mapping, mapping_kind, field, sink, sink_kind) in [
        (
            "MAP-BACKUP",
            "replicate",
            "FIELD-BACKUP",
            "SINK-REPORT-BACKUP",
            "datastore",
        ),
        (
            "MAP-SCREEN",
            "copy",
            "FIELD-SCREEN",
            "SINK-UI-SCREEN",
            "ui_screen",
        ),
        ("MAP-LOG", "copy", "FIELD-LOG", "SINK-LOG", "log"),
        (
            "MAP-EXPORT",
            "copy",
            "FIELD-EXPORT",
            "SINK-EXPORT",
            "export_file",
        ),
        (
            "MAP-RECIPIENT",
            "transfer",
            "FIELD-RECIPIENT",
            "SINK-REPORT-RECIPIENT",
            "outbound_message",
        ),
        (
            "MAP-PROMPT",
            "transfer",
            "FIELD-PROMPT",
            "SINK-LLM-PROMPT",
            "llm_prompt",
        ),
    ] {
        let mapping_row = row(&report, "field-mapping-source", mapping);
        assert_eq!(linked(mapping_row), one("FIELD-REPORT", "data_field"));
        assert_eq!(
            mapping_row["document"]["record"]["kind"], mapping_kind,
            "{mapping}"
        );
        assert_eq!(
            linked(row(&report, "field-mapping-target", mapping)),
            one(field, "data_field")
        );
        let location = row(&report, "data-field-location", field);
        assert_eq!(linked(location), one(sink, "data_sink"));
        assert_eq!(location["linked"][0]["record"]["kind"], sink_kind);
    }
    assert_eq!(
        linked(row(
            &report,
            "connection-has-field-mapping",
            "CONN-PORTAL-LAB"
        )),
        one("MAP-REPORT", "field_mapping")
    );
    assert_eq!(
        linked(row(
            &report,
            "connection-crosses-trust-boundary",
            "CONN-PORTAL-LAB"
        )),
        one("BOUND-INTERNET", "trust_boundary")
    );
}

#[test]
#[trace("FR-017-AC-2")]
fn field_lineage_turbine_aggregation_keeps_input_decisions_distinct() {
    let report = relations(&valid());
    for (mapping, field, decision, status) in [
        ("MAP-T7", "FIELD-T7", "DECISION-APPROVED", "approved"),
        ("MAP-T8", "FIELD-T8", "DECISION-PROPOSED", "proposed"),
    ] {
        let source = row(&report, "field-mapping-source", mapping);
        assert_eq!(source["document"]["record"]["kind"], "transform");
        assert_eq!(linked(source), one(field, "data_field"));
        assert_eq!(
            linked(row(&report, "data-field-classification", field)),
            one("CLASS-TURBINE-ID", "data_classification")
        );
        assert_eq!(
            linked(row(&report, "field-mapping-target", mapping)),
            one("FIELD-TURBINE-AGGREGATE", "data_field")
        );
        let reclassification = row(&report, "field-mapping-reclassification", mapping);
        assert_eq!(
            linked(reclassification),
            one(decision, "class_reclassification")
        );
        assert_eq!(reclassification["linked"][0]["record"]["status"], status);
        let approved = row(&report, "reclassification-source", decision);
        assert_eq!(approved["document"]["record"]["status"], status);
        assert_eq!(
            linked(approved),
            one("CLASS-TURBINE-ID", "data_classification")
        );
        assert_eq!(
            linked(row(&report, "reclassification-result", decision)),
            one("CLASS-TURBINE-AGGREGATE", "data_classification")
        );
    }
    let approval = row(&report, "reclassification-source", "DECISION-APPROVED");
    assert_eq!(
        approval["document"]["record"]["evidence"],
        json!([{"reference": "fleet-disclosure-review", "revision": "review-17"}])
    );
    let proposal = row(&report, "reclassification-source", "DECISION-PROPOSED");
    assert_eq!(
        proposal["document"]["record"],
        json!({"status": "proposed"})
    );
    let destination = row(&report, "data-field-location", "FIELD-TURBINE-AGGREGATE");
    assert_eq!(
        linked(destination),
        one("SINK-TURBINE-SUPPLIER", "data_sink")
    );
    assert_eq!(
        destination["linked"][0]["record"],
        json!({"kind": "outbound_message", "processor": "SupplierFleetAnalytics", "purpose": ["fleet-counts"]})
    );
}

#[test]
#[trace("FR-017-AC-3")]
fn field_lineage_reports_missing_and_unresolved_endpoints() {
    let mapping = "lineage/MAP-REPORT.md";
    let endpoint = "  - {type: maps_to, target: FIELD-REPORT}\n";
    let corpus = variant(
        "field-lineage-missing",
        &[
            (mapping, endpoint, ""),
            (
                mapping,
                "  - {type: via_connection, target: CONN-PORTAL-LAB}\n",
                "",
            ),
            (
                "lineage/FIELD-REPORT.md",
                "relationships:\n  - {type: located_in, target: SINK-ANALYTICS}\n",
                "",
            ),
        ],
    );
    let report = relations(&corpus);
    for (relation, id) in [
        ("field-mapping-target", "MAP-REPORT"),
        ("data-field-location", "FIELD-REPORT"),
        ("connection-has-field-mapping", "CONN-PORTAL-LAB"),
    ] {
        let gap = row(&report, relation, id);
        assert_eq!(gap["state"], "uncovered", "{id}");
        assert_eq!(gap["linked"], json!([]), "{id}");
    }
    assert_eq!(
        rows(&report, "connection-has-field-mapping").len(),
        1,
        "only the connection marked for field lineage is in scope"
    );
    assert_eq!(
        row(&report, "connection-delivers-to-sink", "CONN-DELIVERS")["state"],
        "covered",
        "the payload-level connection still participates in delivery coverage"
    );
    fs::remove_dir_all(corpus).expect("remove fixture variant");

    for (case, target, check) in [
        ("dangling", "FIELD-MISSING", "dangling-reference"),
        ("wrong-type", "SINK-ANALYTICS", "disallowed-edge-target"),
    ] {
        let corpus = variant(
            &format!("field-lineage-{case}"),
            &[(mapping, "FIELD-REPORT", target)],
        );
        let result = findings(&corpus, &[], check);
        assert!(
            result
                .iter()
                .any(|line| line.contains("MAP-REPORT") && line.contains(target)),
            "{check} must name the declaration and {target}: {result:?}"
        );
        fs::remove_dir_all(corpus).expect("remove fixture variant");
    }
    let corpus = variant(
        "field-lineage-unresolved-decision",
        &[("lineage/MAP-T7.md", "DECISION-APPROVED", "DECISION-MISSING")],
    );
    let gap = findings(&corpus, &[], "dangling-reference");
    assert!(
        gap.iter()
            .any(|line| line.contains("MAP-T7") && line.contains("DECISION-MISSING")),
        "the unresolved decision must identify its mapping: {gap:?}"
    );
    fs::remove_dir_all(corpus).expect("remove fixture variant");
    for (case, from, to, expected) in [
        (
            "duplicate-target",
            endpoint,
            "  - {type: maps_to, target: FIELD-REPORT}\n  - {type: maps_to, target: FIELD-BACKUP}\n",
            "relationships",
        ),
        (
            "missing-operation",
            "operation: Rename case.diagnosis to report.finding\n",
            "",
            "operation",
        ),
    ] {
        let corpus = variant(&format!("field-lineage-{case}"), &[(mapping, from, to)]);
        let output = validate(&corpus);
        let location = format!("{}:", corpus.join("spec").join(mapping).display());
        let relevant: Vec<_> = output
            .lines
            .iter()
            .filter_map(|line| {
                line.split_once(location.as_str())
                    .map(|(_, message)| message)
            })
            .collect();
        assert!(
            !output.success && relevant.iter().any(|line| line.contains(expected)),
            "{case} must report {expected}: {relevant:?}"
        );
        fs::remove_dir_all(corpus).expect("remove fixture variant");
    }
}

fn lineage_fixture_git(corpus: &Path, args: &[&str], input: &str) -> String {
    let mut command = Command::new("git")
        .current_dir(corpus)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run git for the pinned fixture");
    command
        .stdin
        .take()
        .expect("git stdin")
        .write_all(input.as_bytes())
        .expect("write fixture object");
    let output = command.wait_with_output().expect("read git output");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("git output is UTF-8")
        .trim()
        .to_owned()
}

fn lineage_fixture_revision(corpus: &Path) -> String {
    lineage_fixture_git(corpus, &["add", "spec"], "");
    let tree = lineage_fixture_git(corpus, &["write-tree"], "");
    lineage_fixture_git(
        corpus,
        &["hash-object", "-t", "commit", "-w", "--stdin"],
        &format!(
            "tree {tree}\nauthor Fixture <fixture@example.invalid> 0 +0000\ncommitter Fixture <fixture@example.invalid> 0 +0000\n\nField lineage fixture\n"
        ),
    )
}

fn run_lineage_query(corpus: &Path, revision: &str, seeds: &[&str], steps: &[Value]) -> Output {
    let request = corpus.join("request.json");
    fs::write(
        &request,
        json!({
            "schema": "quire.path-query/v1",
            "policy": {"id": "field-lineage", "version": "1"},
            "members": [{"repo": MEMBER, "revision": revision, "coverage": "complete"}],
            "scope": "reporting",
            "as_of": "2026-12-21T00:00:00Z",
            "seeds": seeds.iter().map(|id| format!("ix://{MEMBER}/{id}")).collect::<Vec<_>>(),
            "steps": steps,
            "limits": {"max_depth": 8, "max_paths": 10, "max_work": 100}
        })
        .to_string(),
    )
    .expect("write path query");
    run_report(
        &[(MEMBER, corpus)],
        &[
            "--path-query",
            request.to_str().expect("request filename"),
            "--diagnostics-format",
            "json",
        ],
    )
}

fn query_lineage(corpus: &Path, revision: &str, seeds: &[&str], steps: &[Value]) -> Value {
    successful_report(run_lineage_query(corpus, revision, seeds, steps))
}

fn path_step(
    name: &str,
    family: &str,
    direction: &str,
    from_types: &[&str],
    to_types: &[&str],
    conditions: &[Value],
) -> Value {
    json!({
        "name": name,
        "family": family,
        "direction": direction,
        "from_types": from_types,
        "to_types": to_types,
        "repeat": {"min": 1, "max": 1},
        "where": conditions
    })
}

fn lineage_hops(witness: &Value) -> Vec<&str> {
    witness["hops"]
        .as_array()
        .expect("path hops")
        .iter()
        .map(|hop| hop["reached"].as_str().expect("qualified target"))
        .collect()
}

#[test]
#[trace("FR-017-AC-1", "FR-017-AC-2", "FR-017-AC-3", "FR-017-AC-4")]
fn field_lineage_policy_queries_pinned_witnesses_in_both_directions() {
    let corpus = scratch("field-lineage-policy");
    copy_tree(&valid().join("spec"), &corpus.join("spec"));
    lineage_fixture_git(&corpus, &["init", "-q"], "");
    let original = lineage_fixture_revision(&corpus);
    let step = |name: &str,
                family: &str,
                direction: &str,
                from: &str,
                to: &str,
                filter: Option<(&str, &str)>| {
        let conditions: Vec<Value> = filter
            .map(|(field, value)| json!({"on": "target", "field": field, "op": "eq", "value": value}))
            .into_iter()
            .collect();
        path_step(name, family, direction, &[from], &[to], &conditions)
    };
    let maps_from = "agent-ix/spec-objects-architecture:maps_from";
    let maps_to = "agent-ix/spec-objects-architecture:maps_to";
    let located_in = "agent-ix/spec-objects-architecture:located_in";
    let diagnosis = [
        step(
            "rename",
            maps_from,
            "reverse",
            "data_field",
            "field_mapping",
            Some(("kind", "transform")),
        ),
        step(
            "report",
            maps_to,
            "forward",
            "field_mapping",
            "data_field",
            None,
        ),
        step(
            "replicate",
            maps_from,
            "reverse",
            "data_field",
            "field_mapping",
            Some(("kind", "replicate")),
        ),
        step(
            "backup",
            maps_to,
            "forward",
            "field_mapping",
            "data_field",
            None,
        ),
        step(
            "store",
            located_in,
            "forward",
            "data_field",
            "data_sink",
            Some(("kind", "datastore")),
        ),
    ];
    let source = "spec/lineage/MAP-REPORT.md";
    let authored = fs::read_to_string(corpus.join(source)).expect("authored rename");
    fs::write(
        corpus.join(source),
        authored.replace("target: FIELD-REPORT", "target: FIELD-MISSING"),
    )
    .expect("write revised mapping");
    let changed = lineage_fixture_revision(&corpus);
    assert_ne!(original, changed);

    let forward = query_lineage(&corpus, &original, &["FIELD-DIAGNOSIS"], &diagnosis);
    assert_eq!(forward["status"], "complete", "{forward}");
    assert_eq!(forward["paths"].as_array().expect("paths").len(), 1);
    assert_eq!(
        lineage_hops(&forward["paths"][0]),
        [
            "ix://example-org/example-kb/MAP-REPORT",
            "ix://example-org/example-kb/FIELD-REPORT",
            "ix://example-org/example-kb/MAP-BACKUP",
            "ix://example-org/example-kb/FIELD-BACKUP",
            "ix://example-org/example-kb/SINK-REPORT-BACKUP",
        ]
    );
    let occurrence = &forward["paths"][0]["hops"][0]["occurrence"];
    assert_eq!(occurrence["path"], source);
    assert_eq!(occurrence["revision"], original);
    let span: [usize; 2] = serde_json::from_value(occurrence["span"].clone()).expect("span");
    assert_eq!(
        &authored[span[0]..span[1]],
        "- {type: maps_from, target: FIELD-DIAGNOSIS}"
    );

    let broken = query_lineage(&corpus, &changed, &["FIELD-DIAGNOSIS"], &diagnosis);
    assert_eq!(broken["status"], "partial", "{broken}");
    assert_eq!(broken["paths"], json!([]));
    assert_eq!(broken["gaps"][0]["code"], "dangling_target");
    assert_eq!(broken["gaps"][0]["reference"], "FIELD-MISSING");

    let reverse = query_lineage(
        &corpus,
        &original,
        &["SINK-TURBINE-SUPPLIER"],
        &[
            step(
                "output",
                located_in,
                "reverse",
                "data_sink",
                "data_field",
                None,
            ),
            step(
                "aggregate",
                maps_to,
                "reverse",
                "data_field",
                "field_mapping",
                None,
            ),
            step(
                "input",
                maps_from,
                "forward",
                "field_mapping",
                "data_field",
                None,
            ),
        ],
    );
    assert_eq!(reverse["status"], "complete", "{reverse}");
    let inputs: BTreeSet<_> = reverse["paths"]
        .as_array()
        .expect("paths")
        .iter()
        .map(|path| lineage_hops(path)[2])
        .collect();
    assert_eq!(
        inputs,
        BTreeSet::from([
            "ix://example-org/example-kb/FIELD-T7",
            "ix://example-org/example-kb/FIELD-T8",
        ])
    );

    let approved = query_lineage(
        &corpus,
        &original,
        &["FIELD-T7", "FIELD-T8"],
        &[
            step(
                "mapping",
                maps_from,
                "reverse",
                "data_field",
                "field_mapping",
                None,
            ),
            step(
                "decision",
                "agent-ix/spec-objects-architecture:has_reclassification",
                "forward",
                "field_mapping",
                "class_reclassification",
                Some(("status", "approved")),
            ),
            step(
                "result",
                "agent-ix/spec-objects-security:reclassifies_to",
                "forward",
                "class_reclassification",
                "data_classification",
                None,
            ),
        ],
    );
    assert_eq!(approved["status"], "complete", "{approved}");
    assert_eq!(approved["paths"].as_array().expect("paths").len(), 1);
    assert_eq!(
        approved["paths"][0]["root"],
        "ix://example-org/example-kb/FIELD-T7"
    );
    assert_eq!(
        lineage_hops(&approved["paths"][0]),
        [
            "ix://example-org/example-kb/MAP-T7",
            "ix://example-org/example-kb/DECISION-APPROVED",
            "ix://example-org/example-kb/CLASS-TURBINE-AGGREGATE",
        ]
    );
    fs::remove_dir_all(corpus).expect("remove query fixture");
}

#[test]
#[trace("FR-017-AC-4")]
fn field_lineage_policy_covers_context_families_and_excludes_access() {
    let corpus = scratch("field-lineage-policy-families");
    copy_tree(&valid().join("spec"), &corpus.join("spec"));
    lineage_fixture_git(&corpus, &["init", "-q"], "");
    let revision = lineage_fixture_revision(&corpus);
    let families: [(&str, &[&str], &[&str], &str, &str); 8] = [
        (
            "agent-ix/spec-objects-architecture:located_in",
            &["data_field"],
            &["data_schema", "part", "data_sink"],
            "field_001",
            "data_schema_001",
        ),
        (
            "agent-ix/spec-objects-architecture:via_connection",
            &["field_mapping"],
            &["connection"],
            "MAP-REPORT",
            "CONN-PORTAL-LAB",
        ),
        (
            "agent-ix/spec-objects-architecture:carries",
            &["data_field", "connection", "data_sink"],
            &["data_classification"],
            "FIELD-DIAGNOSIS",
            "CLASS-PHI",
        ),
        (
            "agent-ix/spec-objects-architecture:crosses",
            &["connection"],
            &["trust_boundary"],
            "CONN-PORTAL-LAB",
            "BOUND-INTERNET",
        ),
        (
            "agent-ix/spec-objects-architecture:delivers_to",
            &["part", "connection"],
            &["data_sink"],
            "CONN-DELIVERS",
            "SINK-UI-SCREEN",
        ),
        (
            "agent-ix/spec-objects-architecture:has_reclassification",
            &["field_mapping"],
            &["class_reclassification"],
            "MAP-T7",
            "DECISION-APPROVED",
        ),
        (
            "agent-ix/spec-objects-security:reclassifies_from",
            &["class_reclassification"],
            &["data_classification"],
            "DECISION-APPROVED",
            "CLASS-TURBINE-ID",
        ),
        (
            "agent-ix/spec-objects-security:reclassifies_to",
            &["class_reclassification"],
            &["data_classification"],
            "DECISION-APPROVED",
            "CLASS-TURBINE-AGGREGATE",
        ),
    ];
    for (family, from_types, to_types, source, target) in families {
        for (direction, from, to, seed, reached) in [
            ("forward", from_types, to_types, source, target),
            ("reverse", to_types, from_types, target, source),
        ] {
            let step = path_step("edge", family, direction, from, to, &[]);
            let report = query_lineage(&corpus, &revision, &[seed], &[step]);
            assert_eq!(
                report["status"], "complete",
                "{family} {direction}: {report}"
            );
            let root = format!("ix://{MEMBER}/{seed}");
            let destination = format!("ix://{MEMBER}/{reached}");
            assert!(
                report["paths"]
                    .as_array()
                    .expect("paths")
                    .iter()
                    .any(|path| {
                        path["root"] == root && lineage_hops(path) == [destination.as_str()]
                    }),
                "{family} {direction} did not reach {reached}: {report}"
            );
        }
    }
    for (family, from, to) in [
        (
            "agent-ix/spec-objects-security:grants_permission",
            "role",
            "permission",
        ),
        (
            "agent-ix/spec-objects-security:acts_on",
            "permission",
            "asset",
        ),
    ] {
        for (direction, start, end) in [("forward", from, to), ("reverse", to, from)] {
            let step = path_step("access", family, direction, &[start], &[end], &[]);
            let output = run_lineage_query(&corpus, &revision, &["FIELD-DIAGNOSIS"], &[step]);
            let diagnostics = String::from_utf8_lossy(&output.stderr);
            assert_eq!(
                output.status.code(),
                Some(2),
                "{family} {direction}: {diagnostics}"
            );
            assert!(output.stdout.is_empty());
            assert!(
                diagnostics
                    .lines()
                    .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                    .any(|diagnostic| {
                        diagnostic["kind"] == "PathQueryError"
                            && diagnostic["code"] == "policy_refusal"
                            && diagnostic["subject"] == "access"
                    }),
                "{family} {direction} did not report the access exclusion: {diagnostics}"
            );
        }
    }
    fs::remove_dir_all(corpus).expect("remove query fixture");
}

/// A scratch copy of the valid corpus with each `(file, from, to)` applied.
fn variant(name: &str, edits: &[(&str, &str, &str)]) -> PathBuf {
    let dir = scratch(name);
    copy_tree(&valid(), &dir);
    for (file, from, to) in edits {
        let path = dir.join("spec").join(file);
        let text = fs::read_to_string(&path).expect("corpus document");
        assert!(text.contains(from), "{file} lacks {from:?}");
        fs::write(&path, text.replacen(from, to, 1)).expect("write variant");
    }
    dir
}

/// Write `text` as `spec/<file>` of a corpus.
fn add(dir: &Path, file: &str, text: &str) {
    let path = dir.join("spec").join(file);
    fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    fs::write(path, text).expect("write document");
}

/// Findings of `quire validate --okf --strict <extra>` over a corpus that end
/// with `[check]`.
fn findings(corpus: &Path, extra: &[&str], check: &str) -> Vec<String> {
    let output = Command::new(quire())
        .args(["validate", "--okf", "--strict"])
        .args(support::module_args())
        .args(extra)
        .arg("--repo")
        .arg(format!("{MEMBER}={}", corpus.display()))
        .output()
        .expect("run quire validate");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    corpus_findings(&lines, corpus)
        .into_iter()
        .filter(|line| line.trim_end().ends_with(&format!("[{check}]")))
        .collect()
}

/// A requirement in scope of the segregation relations: it satisfies the
/// control and is realized by `query_planner`.
const SCOPED_FR: &str = "---
id: FR-007
title: \"Isolate the score cache\"
type: FR
relationships:
  - target: \"ix://example-org/example-kb/CTRL-001\"
    type: \"satisfies\"
  - target: \"ix://example-org/example-kb/query_planner\"
    type: \"requirement_realized_by\"
---
# FR-007: Isolate the score cache

## Description

The system SHALL keep the score cache apart from the query path.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-007-AC-1 | The behaviour is observable | Test |

## Dependencies

- **Upstream**: none
- **Downstream**: none
";

/// The same requirement, linked to nothing.
fn unlinked_fr(id: &str) -> String {
    let start = SCOPED_FR.find("relationships:").expect("relationships");
    let end = SCOPED_FR.find("---\n# ").expect("frontmatter end");
    format!("{}{}", &SCOPED_FR[..start], &SCOPED_FR[end..]).replace("FR-007", id)
}

/// Implements: FR-010-AC-4, FR-010-AC-5, FR-010-AC-6.
#[test]
fn each_design_element_kind_covers_its_requirement() {
    let report = relations(&valid());
    let fr = "fr-has-design-element";
    assert_eq!(
        linked(row(&report, fr, "FR-001")),
        one("identity_service", "part")
    );
    assert_eq!(
        linked(row(&report, fr, "FR-002")),
        one("CONN-PORTAL-LAB", "connection")
    );
    // FR-003 authors the inverse toward the part; the part authors nothing.
    assert_eq!(
        linked(row(&report, fr, "FR-003")),
        one("scoring_engine", "part")
    );
    assert_eq!(
        linked(row(&report, fr, "FR-004")),
        one("query_planner", "part")
    );
    assert_eq!(
        linked(row(&report, "nfr-has-design-element", "NFR-001")),
        one("ADR-001", "ADR")
    );
    for relation in [fr, "nfr-has-design-element"] {
        for entry in rows(&report, relation) {
            assert_eq!(entry["state"], json!("covered"), "{entry}");
        }
    }
}

/// Implements: FR-010-AC-5.
#[test]
fn an_edge_authored_both_ways_joins_once() {
    let corpus = variant(
        "both-ways",
        &[(
            "part.md",
            "object: part\n---",
            "object: part\nrelationships:\n  - target: \"ix://example-org/example-kb/FR-003\"\n    type: \"realizes_requirement\"\n---",
        )],
    );
    let report = relations(&corpus);
    let _ = fs::remove_dir_all(&corpus);
    assert_eq!(
        linked(row(&report, "fr-has-design-element", "FR-003")),
        one("scoring_engine", "part")
    );
}

/// Implements: FR-010-AC-6.
#[test]
fn an_edge_from_outside_the_design_kinds_leaves_a_gap_without_a_kind_mismatch() {
    let corpus = variant(
        "data-schema-edge",
        &[
            (
                "design/query_planner.md",
                "  - target: \"ix://example-org/example-kb/FR-004\"\n    type: \"realizes_requirement\"\n",
                "",
            ),
            (
                "design/order_schema.md",
                "object: data_schema\n",
                "object: data_schema\nrelationships:\n  - target: \"ix://example-org/example-kb/FR-004\"\n    type: \"realizes_requirement\"\n",
            ),
        ],
    );
    let report = relations(&corpus);
    let _ = fs::remove_dir_all(&corpus);
    let gap = row(&report, "fr-has-design-element", "FR-004");
    assert_eq!(gap["state"], json!("uncovered"));
    assert_eq!(gap["linked"], json!([]));
    assert_eq!(gap["kind_mismatch"], json!([]));
}

/// A record under `design/` that realizes `requirement`.
fn realizing(id: &str, kind: &str, requirement: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: \"{id}\"\ntype: {kind}\nobject: {kind}\nrelationships:\n  - target: \"ix://example-org/example-kb/{requirement}\"\n    type: \"realizes_requirement\"\n---\n# {id}\n"
    )
}

/// The module under `tests/fixtures/modules/design-kinds` stands in for a module
/// that builds on this one.
#[test]
#[trace("FR-010-AC-9", "FR-010-AC-12", "FR-010-AC-13")]
fn only_a_record_of_a_design_type_covers_its_requirement() {
    let corpus = variant("other-module", &[]);
    add(&corpus, "functional/FR-009.md", &unlinked_fr("FR-009"));
    add(&corpus, "functional/FR-018.md", &unlinked_fr("FR-018"));
    let itself = unlinked_fr("FR-019").replacen(
        "type: FR\n",
        "type: FR\nrelationships:\n  - target: \"ix://example-org/example-kb/FR-019\"\n    type: \"realizes_requirement\"\n",
        1,
    );
    assert!(itself.contains("realizes_requirement"));
    add(&corpus, "functional/FR-019.md", &itself);
    add(
        &corpus,
        "design/billing.md",
        &realizing("billing", "governed_asset", "FR-009"),
    );
    add(
        &corpus,
        "design/keep_scores.md",
        &realizing("keep_scores", "test_policy", "FR-018"),
    );
    let module = fixtures()
        .join("modules/design-kinds")
        .display()
        .to_string();
    let extra = ["--module", module.as_str()];
    let report = report(&[(MEMBER, &corpus)], &extra);
    let reported = findings(&corpus, &extra, "requirement-without-design");
    let refused = findings(&corpus, &extra, "disallowed-edge-type");
    let undeclared = findings(&corpus, &[], "undeclared-relation-vocabulary");
    let _ = fs::remove_dir_all(&corpus);
    let relation = "fr-has-design-element";
    let covered = row(&report, relation, "FR-009");
    assert_eq!(covered["state"], json!("covered"));
    assert_eq!(linked(covered), one("billing", "governed_asset"));
    for id in ["FR-018", "FR-019"] {
        let gap = row(&report, relation, id);
        assert_eq!(gap["state"], json!("uncovered"), "{gap}");
        assert_eq!(gap["linked"], json!([]), "{gap}");
    }
    assert_eq!(reported.len(), 2, "{reported:?}");
    for rejected in [
        "rejected: 'keep_scores' ('test_policy')",
        "rejected: 'FR-019' ('FR')",
    ] {
        assert!(
            reported.iter().any(|line| line.contains(rejected)),
            "{reported:?}"
        );
    }
    for id in ["billing", "keep_scores"] {
        assert!(!refused.iter().any(|line| line.contains(id)), "{refused:?}");
    }
    assert!(undeclared.is_empty(), "{undeclared:?}");
}

/// Implements: FR-010-AC-10.
#[test]
fn an_edge_to_an_acceptance_criterion_covers_its_requirement() {
    let corpus = variant(
        "criterion-edge",
        &[(
            "design/identity_service.md",
            "  - target: \"ix://example-org/example-kb/FR-001\"\n    type: \"realizes_requirement\"\n",
            "",
        )],
    );
    let report = relations(&corpus);
    let clean = corpus_findings(&validate(&corpus).lines, &corpus);
    let _ = fs::remove_dir_all(&corpus);
    let covered = row(&report, "fr-has-design-element", "FR-001");
    assert_eq!(covered["state"], json!("covered"));
    assert_eq!(linked(covered), one("identity_service", "part"));
    assert!(clean.is_empty(), "{}", clean.join("\n"));
}

/// Implements: FR-010-AC-7.
#[test]
fn a_part_in_another_repository_covers_a_requirement() {
    let dir = scratch("two-members");
    let (req, arch) = (dir.join("req"), dir.join("arch"));
    copy_tree(&valid(), &arch);
    fs::create_dir_all(req.join("spec")).expect("req");
    fs::rename(arch.join("spec/functional"), req.join("spec/functional"))
        .expect("split the requirements");
    let moved = ["FR-001", "FR-002", "FR-003", "FR-004", "NFR-001"];
    for member in [&req, &arch] {
        for path in support::files(member) {
            let path = member.join(path);
            let mut text = fs::read_to_string(&path).expect("document");
            for id in moved {
                text = text.replace(
                    &format!("ix://example-org/example-kb/{id}"),
                    &format!("ix://example-org/req/{id}"),
                );
            }
            text = text.replace("ix://example-org/example-kb/", "ix://example-org/arch/");
            fs::write(&path, text).expect("rewrite");
        }
    }
    let both = report(
        &[("example-org/req", &req), ("example-org/arch", &arch)],
        &[],
    );
    let only = report(&[("example-org/req", &req)], &[]);
    let _ = fs::remove_dir_all(&dir);
    let covered = row(&both, "fr-has-design-element", "FR-001");
    assert_eq!(covered["state"], json!("covered"));
    assert_eq!(covered["linked"][0]["repo"], json!("example-org/arch"));
    // Without the part's repository its edge is absent: FR-001 is a gap with
    // nothing dangling, while FR-003 keeps the inverse it authors as dangling.
    let gap = row(&only, "fr-has-design-element", "FR-001");
    assert_eq!(gap["state"], json!("uncovered"));
    assert_eq!(gap["dangling"], json!([]));
    let authored = row(&only, "fr-has-design-element", "FR-003");
    assert_eq!(authored["state"], json!("uncovered"));
    assert_ne!(authored["dangling"], json!([]));
}

/// Implements: FR-010-AC-8.
#[test]
fn a_missing_design_element_is_an_advisory_a_key_maps_off() {
    let corpus = variant("no-design", &[]);
    add(&corpus, "functional/FR-009.md", &unlinked_fr("FR-009"));
    let check = "requirement-without-design";
    let plain = findings(&corpus, &[], check);
    let off = findings(
        &corpus,
        &["--severity", &format!("trace:{check}=off")],
        check,
    );
    let _ = fs::remove_dir_all(&corpus);
    assert_eq!(plain.len(), 1, "{plain:?}");
    assert!(plain[0].starts_with("warning:") && plain[0].contains("FR-009"));
    assert!(off.is_empty(), "{off:?}");
}

/// Implements: FR-013-AC-5, FR-013-AC-6, FR-013-AC-9, FR-014-AC-5, FR-014-AC-7.
#[test]
#[trace("FR-017-AC-4")]
fn connections_and_classifications_list_both_views_with_their_record_keys() {
    let report = relations(&valid());
    let forward = "connection-carries-classification";
    let reverse = "classification-carried-by-connection";
    let carried = [
        ("planner_to_scoring", "CLASS-PHI"),
        ("CONN-PORTAL-LAB", "CLASS-PHI"),
        ("CONN-PORTAL-LAB", "CLASS-PUBLIC"),
        ("public_link", "CLASS-PUBLIC"),
        ("CONN-DELIVERS", "CLASS-PHI"),
    ];
    assert_eq!(
        pairs(&report, forward),
        carried.iter().map(|(a, b)| pair(a, b)).collect()
    );
    assert_eq!(
        pairs(&report, reverse),
        carried.iter().map(|(a, b)| pair(b, a)).collect()
    );
    assert_eq!(
        row(&report, forward, "bare_link")["state"],
        json!("uncovered")
    );
    assert_eq!(
        row(&report, reverse, "CLASS-UNCARRIED")["state"],
        json!("uncovered")
    );
    for relation in [forward, reverse] {
        for entry in rows(&report, relation).iter().flat_map(|row| {
            std::iter::once(&row["document"]).chain(row["linked"].as_array().expect("linked"))
        }) {
            let record = entry.get("record").cloned().unwrap_or(json!({}));
            if entry["id"] == json!("CLASS-PHI") {
                assert_eq!(record, json!({"regulatedCategories": ["health"]}));
            } else {
                assert!(record.get("regulatedCategories").is_none(), "{entry}");
            }
        }
    }
    assert!(!report.to_string().contains("\"level\""));
    let crossing = row(
        &report,
        "connection-crosses-trust-boundary",
        "CONN-PORTAL-LAB",
    );
    assert_eq!(linked(crossing), one("BOUND-INTERNET", "trust_boundary"));
    assert_eq!(
        crossing["linked"][0]["record"],
        json!({"trust_level": "untrusted"})
    );
}

/// Implements: FR-013-AC-9.
#[test]
fn an_out_of_vocabulary_category_never_reaches_the_report() {
    let corpus = variant(
        "bad-category",
        &[(
            "design/CLASS-UNCARRIED.md",
            "object: data_classification\n",
            "object: data_classification\nregulated_categories: [medical]\n",
        )],
    );
    let report = relations(&corpus);
    let _ = fs::remove_dir_all(&corpus);
    let entry = &row(
        &report,
        "classification-carried-by-connection",
        "CLASS-UNCARRIED",
    )["document"];
    assert!(
        entry
            .get("record")
            .is_none_or(|record| record.get("regulatedCategories").is_none()),
        "{entry}"
    );
}

/// Implements: FR-013-AC-3, FR-013-AC-4.
#[trace("FR-013-AC-3")]
#[test]
fn the_opt_in_classification_checks_report_the_gaps() {
    let opted = [
        "--severity",
        "trace:connection-without-classification=warning",
        "--severity",
        "trace:classification-without-connection=warning",
    ];
    let connections = findings(&valid(), &opted, "connection-without-classification");
    assert_eq!(connections.len(), 1, "{connections:?}");
    assert!(connections[0].contains("bare_link"));
    let classes = findings(&valid(), &opted, "classification-without-connection");
    let class_ids: BTreeSet<&str> = classes
        .iter()
        .filter_map(|finding| {
            [
                "CLASS-UNCARRIED",
                "CLASS-TURBINE-ID",
                "CLASS-TURBINE-AGGREGATE",
            ]
            .into_iter()
            .find(|id| finding.contains(&format!("nothing reaches '{id}' by 'carries'")))
        })
        .collect();
    assert_eq!(classes.len(), 3, "{classes:?}");
    assert_eq!(
        class_ids,
        BTreeSet::from([
            "CLASS-UNCARRIED",
            "CLASS-TURBINE-ID",
            "CLASS-TURBINE-AGGREGATE"
        ]),
        "{classes:?}"
    );
}

/// Implements: FR-015-AC-6.
#[test]
#[trace("FR-017-AC-4")]
fn deliveries_list_each_sink_kind_and_authored_processor() {
    let report = relations(&valid());
    for (relation, source, sinks) in [
        (
            "connection-delivers-to-sink",
            "CONN-DELIVERS",
            [
                ("SINK-UI-SCREEN", "ui_screen"),
                ("SINK-LOG", "log"),
                ("SINK-EXPORT", "export_file"),
                ("SINK-ANALYTICS", "analytics_event"),
            ],
        ),
        (
            "part-delivers-to-sink",
            "PART-DELIVERS",
            [
                ("SINK-LLM-PROMPT", "llm_prompt"),
                ("SINK-TOOL-CALL", "tool_call"),
                ("SINK-MESSAGE", "outbound_message"),
                ("SINK-DATASTORE", "datastore"),
            ],
        ),
    ] {
        let entries = row(&report, relation, source)["linked"]
            .as_array()
            .expect("linked")
            .clone();
        let found: BTreeSet<(String, String)> = entries
            .iter()
            .map(|entry| {
                assert!(
                    entry["record"].get("processorAgreement").is_some(),
                    "{entry}"
                );
                (
                    entry["id"].as_str().expect("id").to_string(),
                    entry["record"]["kind"].as_str().expect("kind").to_string(),
                )
            })
            .collect();
        assert_eq!(found, sinks.iter().map(|(a, b)| pair(a, b)).collect());
        for (sink, processor) in [
            ("SINK-LLM-PROMPT", "EXT-MODEL-PROVIDER"),
            ("SINK-TOOL-CALL", "PART-SINK-PROCESSOR"),
        ] {
            if let Some(entry) = entries.iter().find(|entry| entry["id"] == json!(sink)) {
                assert_eq!(entry["record"]["processor"], json!(processor));
            }
        }
    }
}

/// Implements: FR-015-AC-9.
#[test]
#[trace("FR-015-AC-9")]
fn flow_facts_carry_each_sink_as_authored() {
    let flow = report(&[(MEMBER, &valid())], &["--flow"]);
    let sinks = flow["facts"]["data_sink"].as_array().expect("sink facts");
    let ids: BTreeSet<String> = sinks
        .iter()
        .map(|fact| fact["id"].as_str().expect("id").to_string())
        .collect();
    let corpus = valid();
    let expected: BTreeSet<String> = support::files(&corpus.join("spec"))
        .into_iter()
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .filter_map(|path| {
            let document = fs::read_to_string(corpus.join("spec").join(&path)).expect("document");
            let frontmatter = document
                .strip_prefix("---\n")
                .and_then(|contents| contents.split_once("\n---\n"))
                .map(|(frontmatter, _)| frontmatter)
                .expect("document frontmatter");
            if !frontmatter
                .lines()
                .any(|line| line.trim() == "object: data_sink")
            {
                return None;
            }
            Some(
                frontmatter
                    .lines()
                    .find_map(|line| line.strip_prefix("id:").map(str::trim))
                    .expect("data_sink fixture has id")
                    .trim_matches('"')
                    .to_string(),
            )
        })
        .collect();
    assert_eq!(ids, expected);
    let prompt = sinks
        .iter()
        .find(|fact| fact["id"] == json!("SINK-LLM-PROMPT"))
        .expect("SINK-LLM-PROMPT");
    assert_eq!(
        prompt["fields"],
        json!({
            "id": "SINK-LLM-PROMPT",
            "kind": "llm_prompt",
            "processor": "EXT-MODEL-PROVIDER",
            "processor_agreement": "not_covered",
            "purpose": ["triage-summary"],
            "region": ["US"],
            "audience_roles": ["triage-agent"],
        })
    );
    assert_eq!(prompt["edges"], json!([]));
    assert_eq!(flow["denials"], json!([]));
}

/// Implements: FR-016-AC-4, FR-016-AC-5, FR-016-AC-6, FR-016-AC-7.
#[test]
fn a_scoped_requirement_is_segregated_by_a_part_connection_or_adr() {
    let report = relations(&valid());
    let fr = "fr-has-segregation";
    assert_eq!(
        linked(row(&report, fr, "FR-005")),
        one("query_planner", "part")
    );
    // FR-006 authors the inverse toward the connection.
    assert_eq!(
        linked(row(&report, fr, "FR-006")),
        one("planner_to_scoring", "connection")
    );
    // Realization is a separate fact: FR-005 is realized by the same part.
    assert_eq!(
        row(&report, "fr-has-design-element", "FR-005")["state"],
        json!("covered")
    );
    // A requirement no control links to has no segregation row.
    let scoped: BTreeSet<String> = rows(&report, fr)
        .iter()
        .map(|row| row["document"]["id"].as_str().expect("id").to_string())
        .collect();
    assert_eq!(scoped, ["FR-005", "FR-006"].map(String::from).into());

    let corpus = variant(
        "adr-segregates",
        &[(
            "segregation/ADR-002.md",
            "relationships:\n",
            "relationships:\n  - target: \"ix://example-org/example-kb/FR-007\"\n    type: \"segregates_for_requirement\"\n",
        )],
    );
    add(&corpus, "functional/FR-007.md", SCOPED_FR);
    let report = relations(&corpus);
    let clean = corpus_findings(&validate(&corpus).lines, &corpus);
    let _ = fs::remove_dir_all(&corpus);
    assert_eq!(linked(row(&report, fr, "FR-007")), one("ADR-002", "ADR"));
    assert!(clean.is_empty(), "{}", clean.join("\n"));
}

/// Implements: FR-016-AC-8.
#[test]
fn a_missing_segregation_is_a_tunable_warning() {
    let corpus = variant("unsegregated", &[]);
    add(&corpus, "functional/FR-007.md", SCOPED_FR);
    let check = "fr-without-segregation";
    let plain = findings(&corpus, &[], check);
    let error = findings(
        &corpus,
        &["--severity", &format!("trace:{check}=error")],
        check,
    );
    let off = findings(
        &corpus,
        &["--severity", &format!("trace:{check}=off")],
        check,
    );
    let _ = fs::remove_dir_all(&corpus);
    assert_eq!(plain.len(), 1, "{plain:?}");
    assert!(plain[0].starts_with("warning:") && plain[0].contains("FR-007"));
    assert_eq!(error.len(), 1, "{error:?}");
    assert!(!error[0].starts_with("warning:"), "{error:?}");
    assert!(off.is_empty(), "{off:?}");
}

/// Implements: FR-012-AC-14, FR-012-AC-18.
#[test]
fn an_unassigned_part_is_reported_only_when_the_key_is_enabled() {
    let check = "unassigned-class";
    assert!(findings(&valid(), &[], check).is_empty());
    let enabled = findings(
        &valid(),
        &["--severity", &format!("trace:{check}=warning")],
        check,
    );
    assert!(
        enabled.iter().any(|line| line.contains("pump_display")),
        "{enabled:?}"
    );
    for assigned in ["pump_controller", "pump_monitor", "pump_logger"] {
        assert!(
            !enabled
                .iter()
                .any(|line| line.contains(&format!("'{assigned}'"))),
            "{assigned}: {enabled:?}"
        );
    }
}
