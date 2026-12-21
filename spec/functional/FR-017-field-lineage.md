---
id: FR-017
title: "Declare field-level lineage across mappings, locations and connections"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-architecture/FR-013"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-architecture/FR-014"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-architecture/FR-015"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-046"
    type: depends_on
  - target: "ix://agent-ix/spec-objects-security/FR-047"
    type: depends_on
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-103"
    type: depends_on
---
# FR-017: Declare field-level lineage across mappings, locations and connections

## Description

The module SHALL represent each data field as an addressable declaration and
each source-to-target mapping as a separate declaration. A field denotes a
particular occurrence in a modeled schema, component or sink, so a stored
copy and an exported copy can have distinct identities and paths.

## Behavior

- A `data_field` SHALL have an object id and a nonblank `field_path` naming
  the field within its location. Its `located_in` relationship identifies a
  `data_schema`, `part` or `data_sink`. Its optional `carries` relationships
  state classifications explicitly assigned to that field.
- A `field_mapping` SHALL state one kind from `copy`, `replicate`, `transfer`
  and `transform`. A transform SHALL carry a nonblank `operation` describing
  what it does, including rename, projection or aggregation where applicable.
  The intended mapping has one `maps_from` source and one `maps_to` target,
  both `data_field` declarations. Model a join with one mapping per input,
  and a fork with one mapping per output. A `via_connection` edge records
  the connection used when there is one.
- The module SHALL project missing mapping endpoints as uncovered relations.
  An authored link to an unresolved endpoint remains a dangling reference.
  A connection with field-level lineage in scope but no mapping can be
  identified by the reverse `via_connection` coverage relation. That
  completeness check is off by default, as existing connection models can
  remain at payload granularity. Relation checks for the endpoints and
  location are warnings and can be promoted by the project.
- Field destinations SHALL use existing sink kinds and links. A stored or
  replicated copy can reside in a `datastore`. A UI surface, log, export,
  outbound recipient, prompt or tool call uses its existing `data_sink`
  kind. A sink's processor and purpose remain its authored attributes. A
  connection's `crosses` and `delivers_to` edges retain their meaning.
- A mapping SHALL carry every source classification forward
  along its branch unless a resolved, matching approved decision explicitly
  substitutes one class. The mapping's `has_reclassification` relationship
  supplies the decision. Each replacement applies only to the named source
  class on that mapping. Other classes are carried forward. An independently
  assigned destination class adds a fact and does not discharge a source
  class. Missing or ambiguous mappings, unresolved or ambiguous approvals,
  and unsupported changes remain gaps for lineage consumers. A proposed or
  rejected decision supplies no authority to change a class. The module
  declares the facts and the coverage checks. Classification across
  hops is evaluated by lineage consumers.
- The module SHALL expose those authored edges in FR-103 path families
  with explicit forward and reverse traversal at declared confidence in its
  `field-lineage` version `1` policy. It SHALL include dispositions for
  the security decision edges and exclude the security access families.
  Traverse from a field to its mapping via reverse `maps_from`, then
  forward `maps_to` to the next field. The reverse path uses the opposite
  sequence. Families for location, on-connection context, classification
  and reclassification are independent steps.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-017-AC-1 | A clinical fixture preserves the diagnosis source assignment through the authored reporting rename and subsequent copy, replica and transfer paths, and exposes the storage, screen, log, export, recipient, AI sink, connection and boundary facts through typed relations. The transformed field may have no independent assignment and the rename has no reclassification decision. | Test |
| FR-017-AC-2 | A turbine fixture records both inputs to an aggregation, the aggregate field, its supplier destination and the exact reclassification decision linked to one mapping. A separate mapping with an unapproved decision leaves the class-change authority absent. | Test |
| FR-017-AC-3 | A missing mapping endpoint or field location appears as uncovered. An unresolved endpoint yields a named dangling reference. A duplicate mapping endpoint, endpoint of an incorrect kind or transform without an operation fails validation. | Test |
| FR-017-AC-4 | The manifest exposes the typed FR-103 families and both permitted directions without changing the legacy connection schema, connection category projection, or sink kinds. | Test |

## Dependencies

- [FR-013](./FR-013-connection-carries-data-classification.md), [FR-014](./FR-014-connection-crosses-trust-boundary.md) and [FR-015](./FR-015-data-sink.md) define the connection and destination facts.
- Security [FR-046](ix://agent-ix/spec-objects-security/FR-046) and [FR-047](ix://agent-ix/spec-objects-security/FR-047) define the classification and approval records.
- Quire [FR-084](ix://agent-ix/quire-rs/spec/functional/FR-084) and [FR-103](ix://agent-ix/quire-rs/spec/functional/FR-103) supply relation coverage and traversal.
- The fixtures load the architecture module and Security 0.21.0 with explicit module roots using Quire CLI 0.58.0 and engine 0.72.0.
