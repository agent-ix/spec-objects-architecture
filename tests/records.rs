//! What Quire extracts from the valid corpus: the operations, fields, clauses,
//! record keys and systems models the documents author, read with
//! `quire extract --semantic`.

mod support;

use std::fs;

use serde_json::{Value, json};
use support::{copy_tree, extract_semantic, fixtures, root, scratch};

const BUNDLE: &str = "ix://example-org/example-kb";
const KERNEL_SCALARS: [&str; 9] = [
    "UUID",
    "Boolean",
    "Integer",
    "Decimal",
    "String",
    "Timestamp",
    "Duration",
    "Bytes",
    "JsonObject",
];

/// Every exported object type; its valid corpus document is `spec/<type>.md`.
const TYPES: [&str; 17] = [
    "api_endpoint",
    "data_schema",
    "data_sink",
    "data_field",
    "field_mapping",
    "queue",
    "action",
    "ui_component",
    "interface",
    "external_contract",
    "extension_point",
    "binary_format",
    "rate_limit",
    "part",
    "port",
    "connection",
    "allocation",
];

fn spec(document: &str) -> String {
    format!("spec/{document}.md")
}

/// The semantic extraction of a valid corpus document, with no diagnostic.
fn semantic(document: &str) -> Value {
    clean(
        extract_semantic(&fixtures().join("valid"), &spec(document)),
        document,
    )
}

fn clean(semantic: Value, document: &str) -> Value {
    assert_eq!(semantic["diagnostics"], json!([]), "{document}: {semantic}");
    semantic
}

fn record(document: &str) -> Value {
    semantic(document)["record"].clone()
}

fn keys(value: &Value) -> Vec<String> {
    let mut keys: Vec<String> = value
        .as_object()
        .map(|object| object.keys().cloned().collect())
        .unwrap_or_default();
    keys.sort();
    keys
}

fn names(items: &Value) -> Vec<String> {
    items
        .as_array()
        .expect("array")
        .iter()
        .map(|item| item["name"].as_str().expect("name").to_string())
        .collect()
}

fn id(document: &str) -> String {
    format!("{BUNDLE}/{document}")
}

/// The type targets every field, parameter and return of a record names.
fn type_targets(semantic: &Value) -> Vec<String> {
    let mut targets = Vec::new();
    let mut push = |reference: &Value| {
        let target = &reference["target"];
        targets.push(target["value"].as_str().expect("target value").to_string());
    };
    for field in semantic["fields"].as_array().into_iter().flatten() {
        push(&field["type"]);
    }
    for operation in semantic["operations"].as_array().into_iter().flatten() {
        for param in operation["params"].as_array().into_iter().flatten() {
            push(&param["type"]);
        }
        if operation.get("returns").is_some() {
            push(&operation["returns"]);
        }
    }
    targets
}

/// Implements: FR-005-AC-3, FR-006-AC-5.
#[test]
fn every_type_document_extracts_clean_and_names_only_scalars_or_bundle_types() {
    for kind in TYPES {
        let semantic = semantic(kind);
        for target in type_targets(&semantic) {
            assert!(
                KERNEL_SCALARS.contains(&target.as_str())
                    || target.starts_with(&format!("{BUNDLE}/type/")),
                "{kind}: {target}"
            );
        }
    }
    // A type cell naming another declaration by title resolves to its id.
    let endpoint = semantic("api_endpoint");
    assert!(
        type_targets(&endpoint).contains(&format!("{BUNDLE}/type/data_schema_001")),
        "{endpoint}"
    );
}

/// Implements: FR-005-AC-4.
#[test]
fn availability_states_match_each_type() {
    let fields = ["data_schema", "queue", "ui_component"];
    let operations = [
        "api_endpoint",
        "action",
        "interface",
        "external_contract",
        "extension_point",
    ];
    let clauses = [
        "external_contract",
        "extension_point",
        "binary_format",
        "rate_limit",
    ];
    let state = |on: bool| if on { "available" } else { "not_applicable" };
    for kind in TYPES {
        let availability = &semantic(kind)["availability"];
        assert_eq!(
            [
                availability["fields"]["state"].clone(),
                availability["operations"]["state"].clone(),
                availability["clauses"]["state"].clone(),
            ],
            [
                json!(state(fields.contains(&kind))),
                json!(state(operations.contains(&kind))),
                json!(state(clauses.contains(&kind))),
            ],
            "{kind}"
        );
    }
}

/// Implements: FR-005-AC-9, FR-004-AC-2, FR-004-AC-5, FR-004-AC-8.
#[test]
fn the_item_rule_bearing_documents_carry_the_operations_their_schemas_demand() {
    let action = semantic("action");
    assert_eq!(action["operations"].as_array().expect("ops").len(), 1);
    let endpoint = semantic("api_endpoint");
    assert!(
        endpoint["operations"]
            .as_array()
            .expect("ops")
            .iter()
            .any(|op| op.get("returns").is_some())
    );
    let contract = semantic("external_contract");
    assert!(
        contract["operations"]
            .as_array()
            .expect("ops")
            .iter()
            .any(|op| op["post"].as_array().is_some_and(|post| !post.is_empty())),
        "{contract}"
    );
}

/// Implements: FR-008-AC-2.
#[test]
fn each_document_authors_its_record_keys() {
    let expected = [
        ("api_endpoint", vec!["routes"]),
        ("queue", vec!["delivery"]),
        ("external_contract", vec!["provider", "versioning"]),
        (
            "extension_point",
            vec!["exposes", "registration", "stability"],
        ),
        ("interface", vec!["associated_types"]),
        ("binary_format", vec!["endianness", "records"]),
        ("rate_limit", vec!["thresholds"]),
    ];
    for (kind, record_keys) in expected {
        let semantic = semantic(kind);
        assert_eq!(keys(&semantic["record"]), record_keys, "{kind}");
        for key in record_keys {
            assert_eq!(
                semantic["availability"]["recordKeys"][key]["state"],
                json!("available"),
                "{kind}.{key}"
            );
        }
    }
}

/// Implements: FR-008-AC-2, FR-008-AC-5, FR-008-AC-6.
#[test]
fn the_authored_record_values_are_the_ones_the_documents_state() {
    assert_eq!(
        record("external_contract")["provider"],
        json!(id("identity_service"))
    );
    let extension = record("extension_point");
    assert_eq!(extension["exposes"], json!(id("renderer_registry")));
    assert_eq!(
        extension["registration"],
        json!({
            "mechanism": "module_init",
            "conflict": "last_wins",
            "discovery": "registry.register(typeName, entry) at module init; \
                          duplicate registrations log a warning with both module names",
        })
    );
    let endpoint = record("api_endpoint");
    let routes: Vec<&str> = endpoint["routes"]
        .as_array()
        .expect("routes")
        .iter()
        .map(|route| route["operation"].as_str().expect("operation"))
        .collect();
    assert_eq!(
        routes,
        ["upload_artifact", "get_artifact", "stream_artifact_content"]
    );
    assert_eq!(
        record("rate_limit")["thresholds"][2],
        json!({
            "scope": "global",
            "metric": "concurrent_streams",
            "limit": 1000,
            "window": "1m",
            "on_exceeded": {"status": 503, "retry_after": false, "behavior": "the gateway sheds load"},
        })
    );
    let format = record("binary_format");
    assert_eq!(format["endianness"], json!("little"));
    assert_eq!(
        names(&format["records"]),
        ["metadata_block", "posting_tuple"]
    );
    assert_eq!(format["records"][1]["tag"], json!("0x21"));
    assert_eq!(
        format["records"][1]["fields"][2],
        json!({"name": "payload", "offset": 7, "size": "payload_len", "type": "bytes"})
    );
    assert!(
        format["records"]
            .as_array()
            .expect("records")
            .iter()
            .all(|layout| layout.get("magic").is_none())
    );
}

/// Implements: FR-008-AC-4.
#[test]
fn associated_types_come_from_the_table_only() {
    let interface = semantic("interface");
    assert_eq!(
        interface["record"]["associated_types"],
        json!([{"target": {"kind": "KernelScalar", "value": "Bytes"},
                "multiplicity": {"lower": 1, "upper": 1, "ordered": false, "unique": false}}])
    );
    // An interface with no `## Associated Types` table carries no such key.
    let plain = semantic("design/search_service");
    assert!(plain.get("record").is_none(), "{plain}");
    assert_eq!(
        plain["availability"]["recordKeys"]["associated_types"]["state"],
        json!("not_applicable")
    );
}

/// Implements: FR-008-AC-7, FR-004-AC-16.
#[test]
fn a_typed_relation_comes_from_a_relationships_row() {
    let schema = semantic("design/order_schema");
    assert_eq!(
        schema["relations"],
        json!([{
            "verb": "references",
            "category": "traceability",
            "composite": false,
            "target": id("data_schema_001"),
            "multiplicity": {"lower": 1, "upper": 1, "ordered": false, "unique": false},
        }])
    );
}

/// Implements: FR-009-AC-1, FR-009-AC-2.
#[test]
fn a_document_without_an_optional_section_omits_its_key() {
    for (document, absent) in [
        ("optional/rate_limit-without-invariants", "clauses"),
        ("optional/api_endpoint-without-operations", "operations"),
        ("optional/action-without-operations", "operations"),
        ("optional/extension_point-without-invariants", "clauses"),
        ("optional/binary_format-without-invariants", "clauses"),
        (
            "optional/external_contract-without-operations",
            "operations",
        ),
    ] {
        let semantic = semantic(document);
        assert!(semantic.get(absent).is_none(), "{document}: {semantic}");
    }
}

/// Implements: FR-007-AC-6, FR-007-AC-9.
#[test]
fn each_systems_table_lowers_to_its_model() {
    let one = json!({"lower": 1, "upper": 1, "ordered": false, "unique": false});
    let model = |document: &str, member: &str| {
        let mut value = semantic(document)["model"][member].clone();
        if let Some(object) = value.as_object_mut() {
            object.remove("sourceSpan");
        }
        value
    };
    assert_eq!(
        model("part", "part"),
        json!({
            "owner": id("search_service"),
            "declaredType": {"target": {"kind": "SemanticId", "value": id("type/quant_scoring_engine")}},
            "multiplicity": one,
        })
    );
    assert_eq!(
        model("port", "port"),
        json!({
            "owner": id("scoring_engine"),
            "direction": "in",
            "interfaceType": {"target": {"kind": "SemanticId", "value": id("type/quant_codec")}},
            "multiplicity": one,
        })
    );
    assert_eq!(
        model("connection", "connection"),
        json!({
            "sourceEnd": {"type": id("planner_query_out"), "multiplicity": one},
            "targetEnd": {"type": id("score_query_in"), "multiplicity": one},
            "flowDirection": "source-to-target",
        })
    );
    assert_eq!(
        model("allocation", "allocation"),
        json!({
            "sourceElement": id("quant_codec/score_ip_batch"),
            "targetElement": id("scoring_engine"),
        })
    );
}

/// Implements: FR-007-AC-11.
#[test]
fn the_interface_features_table_is_its_feature_order() {
    let text = fs::read_to_string(fixtures().join("valid/spec/interface.md")).expect("interface");
    let rows: Vec<String> = text
        .split("\n## Features\n")
        .nth(1)
        .expect("## Features")
        .lines()
        .filter(|line| line.starts_with('|'))
        .skip(2)
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .next()
                .expect("cell")
                .trim()
                .to_string()
        })
        .collect();
    let order = semantic("interface")["model"]["featureOrder"].clone();
    assert_eq!(names(&order), rows);
    assert!(
        order
            .as_array()
            .expect("order")
            .iter()
            .all(|entry| entry["kind"] == json!("operation"))
    );
}

/// Implements: FR-012-AC-3, FR-012-AC-4, FR-012-AC-8.
#[test]
fn a_part_carries_its_assigned_class_and_an_unassigned_part_none() {
    assert_eq!(
        record("safety/pump_controller"),
        json!({
            "softwareSafetyClass": "class-2",
            "softwareSafetyClassAssignedBy": "Ada Example",
            "softwareSafetyClassRationale": "Failure can injure the operator.",
        })
    );
    // An item owned by a class-2 part states its own class.
    assert_eq!(
        record("safety/pump_logger")["softwareSafetyClass"],
        json!("class-1")
    );
    for unassigned in ["part", "safety/pump_display"] {
        let semantic = semantic(unassigned);
        assert!(semantic.get("record").is_none(), "{unassigned}: {semantic}");
    }
}

/// Implements: FR-015-AC-1, FR-015-AC-2.
#[test]
fn a_sink_record_carries_its_authored_frontmatter() {
    assert_eq!(
        record("sinks/SINK-LLM-PROMPT"),
        json!({
            "kind": "llm_prompt",
            "processorAgreement": "not_covered",
            "processor": "EXT-MODEL-PROVIDER",
            "region": ["US"],
            "purpose": ["triage-summary"],
            "audienceRoles": ["triage-agent"],
        })
    );
    assert_eq!(
        record("sinks/SINK-LOG"),
        json!({"kind": "log", "processorAgreement": "not_applicable", "purpose": ["operational-debugging"]})
    );
}

/// Implements: FR-005-AC-2, FR-005-CON-2.
#[test]
fn table_and_sysml_skeletons_extract_to_identical_fields() {
    for kind in ["data_schema", "queue", "ui_component"] {
        let table = semantic(kind);
        let corpus = scratch(&format!("records-{kind}"));
        copy_tree(&fixtures().join("valid"), &corpus);
        fs::copy(
            root()
                .join("spec_objects_architecture/skeletons")
                .join(format!("{kind}.sysml.md")),
            corpus.join(spec(kind)),
        )
        .expect("swap in the sysml skeleton");
        let fence = clean(extract_semantic(&corpus, &spec(kind)), kind);
        let _ = fs::remove_dir_all(&corpus);
        assert_eq!(table["fieldsForm"], json!("table"), "{kind}");
        assert_eq!(fence["fieldsForm"], json!("fence"), "{kind}");
        assert_eq!(table["fields"], fence["fields"], "{kind}");
    }
}
