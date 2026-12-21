import "@typespec/json-schema";
import "@agent-ix/semantic-core";

using TypeSpec.JsonSchema;
using AgentIx.Semantic.Core;

/**
 * Tier-2 architecture object declaration schemas (agent-ix/spec-objects-architecture#8).
 *
 * One model per architecture object type this module contributes, each
 * validating that type's Quire declaration record (fields, relations, clauses,
 * operations; quire-rs FR-070..FR-072) with type-specific required keys,
 * forbidden keys, and item rules (FR-004). Every grammar item is a `$ref` to
 * `@agent-ix/semantic-core` and is never redeclared here (FR-004-CON-1);
 * this namespace contributes archetype shapes only.
 */
@jsonSchema("https://schemas.agent-ix.org/agent-ix/spec-objects-architecture/")
namespace AgentIx.SpecObjects.Architecture;

// ---------------------------------------------------------------------------
// Object frontmatter
// ---------------------------------------------------------------------------

/**
 * The frontmatter id of an artifact whose type is one of this module's object
 * types. It may contain hyphen-separated segments, as in `IF-001`; semantic
 * type and member names remain governed by the core Identifier grammar.
 * The manifest's shared `id` locator carries the same pattern.
 */
@pattern("^[A-Za-z][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*$")
scalar ObjectId extends string;

/**
 * The frontmatter shared by the base architecture object types. Keys beyond
 * these (`relationships`, ...) are governed
 * elsewhere and admitted here.
 */
model ObjectFrontmatter {
  id: ObjectId;
  @minLength(1) title: string;
  @minLength(1) type: string;
  object?: string;
  ...Record<unknown>;
}

// ---------------------------------------------------------------------------
// Open marker models (used only as `@contains` predicates)
// ---------------------------------------------------------------------------

/**
 * Open marker: a `FieldDecl` flagged as identity. Deliberately open so it
 * matches any identity-flagged field.
 */
model IdentityField {
  identity: true;
}

/** Open marker: an `OperationDecl` that declares a return value. */
model ReturningOperation {
  returns: TypeRef;
}

/**
 * Open marker: an `OperationDecl` carrying at least one postcondition — the
 * guarantee shape an external contract exists to pin.
 */
model GuaranteedOperation {
  @minItems(1) post: ClauseRef[];
}

// ---------------------------------------------------------------------------
// Closed architecture vocabularies
// ---------------------------------------------------------------------------

/** The flow direction a systems port declares (QSpec FR-152). */
enum PortDirection {
  in,
  out,
  inout,
}

/**
 * The direction a systems connection declares between its source and target
 * port ends (QSpec FR-152). `undirected` is never a connection direction.
 */
enum ConnectionDirection {
  sourceToTarget: "source-to-target",
  targetToSource: "target-to-source",
  bidirectional: "bidirectional",
}

/** HTTP methods a route may declare. */
enum HttpMethod {
  GET,
  POST,
  PUT,
  PATCH,
  DELETE,
  HEAD,
  OPTIONS,
}

/** Message-delivery guarantee of a queue. */
enum DeliverySemantics {
  at_most_once,
  at_least_once,
  exactly_once,
}

/** Scope over which a queue preserves message order. */
enum OrderingScope {
  none,
  partition,
  global,
}

/** How an external contract signals a change. */
enum VersioningScheme {
  semver,
  date,
  header,
  none,
}

/** What an extension point does with a duplicate registration. */
enum ConflictPolicy {
  last_wins,
  first_wins,
  error,
}

/** The compatibility window an extension point offers implementers. */
enum CompatibilityWindow {
  major,
  minor,
  none,
}

/** Physical field types a binary layout may declare. */
enum LayoutType {
  u8,
  u16,
  u32,
  u64,
  i8,
  i16,
  i32,
  i64,
  f32,
  f64,
  bytes,
  item_pointer,
}

/** Byte order of a persisted binary layout. */
enum Endianness {
  little,
  big,
}

/** The population a rate-limit threshold applies to. */
enum LimitScope {
  per_token,
  per_tenant,
  per_ip,
  global,
}

/** Where classified data is persisted, displayed or sent. */
enum SinkKind {
  ui_screen,
  log,
  export_file,
  analytics_event,
  llm_prompt,
  tool_call,
  outbound_message,
  datastore,
}

/** Whether the processor agreement covers this sink's processor. */
enum ProcessorAgreement {
  covered,
  not_covered,
  not_applicable,
  `unknown`: "unknown",
}

/** A country or region code used to describe a data sink's location. */
@pattern("^([A-Z]{2}|eu|eea)$")
scalar RegionCode extends string;

/** A non-blank purpose label for a data sink. */
@minLength(1)
@pattern(".*\\S.*")
scalar PurposeToken extends string;

// ---------------------------------------------------------------------------
// Architecture value models
// ---------------------------------------------------------------------------

/**
 * One concrete route of an API endpoint.
 *
 * Reader rule JSON Schema cannot express (FR-004): `operation` names an
 * `operations[].name` of the same record. It is stated for the extractor that
 * first populates `routes` and is not claimed as a schema refusal.
 */
model RouteDecl {
  method: HttpMethod;

  @minLength(1) path: string;

  operation: Identifier;
  ...Record<never>;
}

/** The delivery guarantee profile of a queue. */
model DeliveryPolicy {
  semantics: DeliverySemantics;
  ordering?: OrderingScope;
  retention?: string;
  ...Record<never>;
}

/** The change-signalling profile of an external contract. */
model VersioningPolicy {
  scheme: VersioningScheme;
  breaking_change_signal?: string;
  ...Record<never>;
}

/** How implementations register against an extension point. */
model RegistrationPolicy {
  mechanism: Identifier;
  conflict: ConflictPolicy;
  discovery?: string;
  ...Record<never>;
}

/** The compatibility guarantee an extension point offers. */
model StabilityPolicy {
  compatibility: CompatibilityWindow;
  deprecation_window?: string;
  ...Record<never>;
}

/**
 * One physical field of a binary record.
 *
 * A `size` naming an `Identifier` names the one field of the same layout,
 * in this record or another, whose value carries the length; that
 * cross-reference is a reader rule.
 */
model LayoutField {
  name: Identifier;

  @minValue(0) offset: int32;

  size: uint32 | Identifier;

  type: LayoutType;
  ...Record<never>;
}

/** One record type of a persisted binary layout. */
model RecordLayout {
  name: Identifier;
  tag?: string;

  @minValue(0) size?: int32;

  @minItems(1) fields: LayoutField[];

  ...Record<never>;
}

/** What a service does when a rate-limit threshold is exceeded. */
model ExceedResponse {
  @minValue(100)
  @maxValue(599)
  status: int32;

  retry_after?: boolean;
  behavior?: string;
  ...Record<never>;
}

/** One rate-limit threshold. */
model Threshold {
  scope: LimitScope;
  metric: Identifier;

  @minValue(0) limit: float64;

  @minLength(1) window: string;

  on_exceeded: ExceedResponse;
  ...Record<never>;
}

// ---------------------------------------------------------------------------
// Object-type declaration records
// ---------------------------------------------------------------------------

/**
 * A network-addressable endpoint. It declares operations, not data: `fields`
 * is forbidden by the seal, and at least one operation answers with a record.
 */
model ApiEndpoint {
  @minItems(1)
  @contains(ReturningOperation)
  operations?: OperationDecl[];

  routes?: RouteDecl[];
  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  requires?: SemanticId[];
  ...Record<never>;
}

/**
 * A record shape other objects reference by `TypeRef`. It declares data, not
 * behaviour: `operations` is forbidden by the seal.
 */
model DataSchema {
  @minItems(1)
  fields?: FieldDecl[];

  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  ...Record<never>;
}

/** An addressable field occurrence at one schema, part or sink. */
model DataFieldFacts {
  @pattern(".*\\S.*")
  field_path: string;
}

model DataField {
  ...DataFieldFacts;
  ...Record<never>;
}

@extension(
  "allOf",
  #[
    #{
      `properties`: #{
        relationships: #{
          `type`: "array",
          contains: #{ `properties`: #{ `type`: #{ `const`: "located_in" } }, required: #["type"] },
          minContains: 0,
          maxContains: 1,
        },
      },
    },
  ]
)
model DataFieldFrontmatter {
  ...DataFieldFacts;
  ...Record<unknown>;
}

model FieldMappingFacts {
  @extension("enum", #["copy", "replicate", "transfer", "transform"])
  kind: string;
  @pattern(".*\\S.*")
  operation?: string;
}

/** One source-to-target contribution. */
@extension(
  "allOf",
  #[
    #{
      `if`: #{ properties: #{ kind: #{ `const`: "transform" } }, required: #["kind"] },
      `then`: #{ required: #["operation"] },
    },
  ]
)
model FieldMapping {
  ...FieldMappingFacts;
  ...Record<never>;
}

@extension(
  "allOf",
  #[
    #{
      `properties`: #{
        relationships: #{
          `type`: "array",
          allOf: #[
            #{
              contains: #{ `properties`: #{ `type`: #{ `const`: "maps_from" } }, required: #["type"] },
              minContains: 0,
              maxContains: 1,
            },
            #{
              contains: #{ `properties`: #{ `type`: #{ `const`: "maps_to" } }, required: #["type"] },
              minContains: 0,
              maxContains: 1,
            },
            #{
              contains: #{ `properties`: #{ `type`: #{ `const`: "via_connection" } }, required: #["type"] },
              minContains: 0,
              maxContains: 1,
            },
          ],
        },
      },
    },
  ]
)
model FieldMappingFrontmatter {
  ...FieldMappingFacts;
  ...Record<unknown>;
}

/**
 * A message queue. Its `fields` are the message envelope, one of which is the
 * partition key, so at least one is an identity field. `operations` and
 * `relations` are forbidden by the seal: a queue carries messages, it does not
 * expose calls.
 */
model Queue {
  @minItems(1)
  @contains(IdentityField)
  fields?: FieldDecl[];

  delivery?: DeliveryPolicy;
  carries?: SemanticId[];
  clauses?: ClauseRef[];
  ...Record<never>;
}

/**
 * One invokable behaviour. Exactly one operation: an action that declared two
 * invocations would be a process. `fields` is forbidden by the seal.
 */
model Action {
  @minItems(1)
  @maxItems(1)
  operations?: OperationDecl[];

  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  triggers?: SemanticId[];
  ...Record<never>;
}

/**
 * A UI component. Its `fields` are props, which carry no identity of their
 * own — identity belongs to the record a prop references.
 */
model UiComponent {
  @minItems(1)
  @contains(IdentityField)
  @minContains(0)
  @maxContains(0)
  fields?: FieldDecl[];

  operations?: OperationDecl[];
  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  renders?: SemanticId[];
  ...Record<never>;
}

/**
 * A contract within the system: its features, each a field or an operation
 * (QSpec FR-152, FR-208). `featureOrder` orders the interface's own field and
 * operation names as one sequence across both kinds of feature.
 */
model Interface {
  fields?: FieldDecl[];
  operations?: OperationDecl[];
  featureOrder: Identifier[];

  associated_types?: TypeRef[];
  clauses?: ClauseRef[];
  relations?: RelationDecl[];
  ...Record<never>;
}

/**
 * A contract with a system outside this one. It exists to pin guarantees, so it
 * carries at least one clause and at least one operation with a postcondition.
 * `fields` is forbidden by the seal.
 */
model ExternalContract {
  @minItems(1)
  @contains(GuaranteedOperation)
  operations?: OperationDecl[];

  @minItems(1)
  clauses?: ClauseRef[];

  provider?: SemanticId;
  versioning?: VersioningPolicy;
  relations?: RelationDecl[];
  ...Record<never>;
}

/**
 * Pluggability as a first-class node: the operations third-party implementers
 * write against, plus the stability guarantee they rely on. `fields` and
 * `relations` are forbidden by the seal.
 */
model ExtensionPoint {
  @minItems(1)
  operations?: OperationDecl[];

  @minItems(1)
  clauses?: ClauseRef[];

  exposes?: SemanticId;
  registration?: RegistrationPolicy;
  stability?: StabilityPolicy;
  ...Record<never>;
}

/**
 * A persisted binary layout — offsets, strides and endianness JSON Schema has
 * no vocabulary for. It exists to pin layout invariants, so it carries at least
 * one clause; `fields` and `operations` are forbidden by the seal.
 */
model BinaryFormat {
  @minItems(1)
  clauses?: ClauseRef[];

  records?: RecordLayout[];
  endianness?: Endianness;
  serializes?: SemanticId[];
  ...Record<never>;
}

/**
 * A throttling policy. It exists to pin what happens at the limit, so it
 * carries at least one clause; `fields` and `operations` are forbidden by the
 * seal.
 */
model RateLimit {
  @minItems(1)
  clauses?: ClauseRef[];

  thresholds?: Threshold[];
  throttles?: SemanticId[];
  ...Record<never>;
}

/** A place where classified data is rendered, stored, logged or transmitted. */
model DataSink {
  kind: SinkKind;
  processorAgreement: ProcessorAgreement;
  processor?: ObjectId;
  region?: RegionCode[];
  purpose?: PurposeToken[];
  audienceRoles?: ObjectId[];
  relations?: RelationDecl[];
  ...Record<never>;
}

/**
 * Open frontmatter fields used by data-sink flow-rule conditions. Keep these
 * fields inline: the flow-rule loader resolves this schema offline, so it
 * cannot follow external scalar `$ref`s. Their scalar and item constraints
 * mirror ObjectId, RegionCode and PurposeToken without external references.
 */
model DataSinkFrontmatter {
  kind:
    | "ui_screen"
    | "log"
    | "export_file"
    | "analytics_event"
    | "llm_prompt"
    | "tool_call"
    | "outbound_message"
    | "datastore";
  processor_agreement: "covered" | "not_covered" | "not_applicable" | "unknown";
  @pattern("^[A-Za-z][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*$")
  processor?: string;
  @TypeSpec.JsonSchema.extension(
    "items",
    #{ type: "string", pattern: "^[A-Za-z][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*$" },
  )
  audience_roles?: string[];
  @TypeSpec.JsonSchema.extension(
    "items",
    #{ type: "string", pattern: "^([A-Z]{2}|eu|eea)$" },
  )
  region?: string[];
  @TypeSpec.JsonSchema.extension(
    "items",
    #{ type: "string", minLength: 1, pattern: ".*\\S.*" },
  )
  purpose?: string[];
  ...Record<unknown>;
}

// ---------------------------------------------------------------------------
// Systems-model declaration records (FR-007; QSpec FR-152)
// ---------------------------------------------------------------------------
//
// One record per systems kind QSpec FR-152 binds, carrying exactly the members
// FR-152's kind table states beyond the declaration key (the artifact id).
// `interface` is the existing `Interface` model above. Every member is
// required: it is the kind's identity and constraints, not a profile key.

/**
 * A part: a typed, multiplicity-bearing member of its owning composite type.
 * `fields` and `operations` are forbidden by the seal.
 */
@extension("dependentRequired", #{
  softwareSafetyClass: #["softwareSafetyClassAssignedBy", "softwareSafetyClassRationale"],
  softwareSafetyClassAssignedBy: #["softwareSafetyClass"],
  softwareSafetyClassRationale: #["softwareSafetyClass"],
})
model Part {
  owner: SemanticId;
  declaredType: TypeRef;
  multiplicity: Multiplicity;
  /** Human-assigned software safety class; plain string, the vocabulary is declared by the ISO module. Never defaulted. */
  @minLength(1) softwareSafetyClass?: string;
  /** Person who assigned the class. */
  @minLength(1) softwareSafetyClassAssignedBy?: string;
  /** That person's reason for the class. */
  @minLength(1) softwareSafetyClassRationale?: string;
  ...Record<never>;
}

/**
 * The frontmatter a part document may carry for its software safety class.
 * Open and self-contained, with no schema references, declaring only the three properties as
 * plain strings with no value list. Required together.
 */
@extension("dependentRequired", #{
  software_safety_class: #["software_safety_class_assigned_by", "software_safety_class_rationale"],
  software_safety_class_assigned_by: #["software_safety_class"],
  software_safety_class_rationale: #["software_safety_class"],
})
model PartFrontmatter {
  @minLength(1) software_safety_class?: string;
  @minLength(1) software_safety_class_assigned_by?: string;
  @minLength(1) software_safety_class_rationale?: string;
  ...Record<unknown>;
}

/**
 * A port of a part: its owning part, flow direction, interface type (an
 * interface declaration) and multiplicity. `fields` and `operations` are
 * forbidden by the seal.
 */
model Port {
  owner: SemanticId;
  direction: PortDirection;
  interfaceType: TypeRef;
  multiplicity: Multiplicity;
  ...Record<never>;
}

/**
 * One end of a systems connection: the port it attaches to and, optionally, the
 * multiplicity at that end.
 */
model ConnectionEnd {
  type: SemanticId;
  multiplicity?: Multiplicity;
  ...Record<never>;
}

/**
 * A connection between two port ends with a declared flow direction. `fields`
 * and `operations` are forbidden by the seal.
 */
model Connection {
  sourceEnd: ConnectionEnd;
  targetEnd: ConnectionEnd;
  flowDirection: ConnectionDirection;
  ...Record<never>;
}

/**
 * An allocation of a source element (a part, a port or an operation) to a
 * target element (a part). `fields` and `operations` are forbidden by the seal.
 */
model Allocation {
  sourceElement: SemanticId;
  targetElement: SemanticId;
  ...Record<never>;
}
