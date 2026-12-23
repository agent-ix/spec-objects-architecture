---
id: FR-007
title: "Declare the systems-model kinds as object types with construct declarations"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-architecture/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-architecture/FR-002"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-architecture/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-architecture/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/quire-specification/FR-152"
    type: "depends_on"
  - target: "ix://agent-ix/filament-core-service/FR-035"
    type: "depends_on"
  - target: "ix://agent-ix/filament-core-data/FR-141"
    type: "depends_on"
  - target: "ix://agent-ix/filament-core-data/FR-142"
    type: "depends_on"
---
# FR-007: Declare the systems-model kinds as object types with construct declarations

## Description

The module SHALL declare the five QSpec FR-152 systems-model kinds —
`interface`, `part`, `port`, `connection` and `allocation` — each as its own
object type and its own `construct:` declaration (filament-core-service
FR-035 CR-004), with the FR-152 members and no others, so that a systems
model authored in Markdown reaches the IR and the QSL linker through module
data rather than a hard-coded kind list.

## Inputs

- QSpec FR-152 (`ix://agent-ix/quire-specification/FR-152`): the kinds and
  their members.
- QSpec FR-208 in `agent-ix/quire-specification#86`: the meaning ids
  `filament.meaning.systems.<kind>/v1`.
- The FR-035 module-manifest schema, which admits `ObjectTypeEntry.construct`.
- The IR member names `agent-ix/filament-core-data#172` defines in the core
  vocabulary: `owner`, `declaredType`, `multiplicity`, `direction`,
  `interfaceType`, `sourceEnd`, `targetEnd`, `flowDirection`,
  `sourceElement`, `targetElement`, `fields`, `operations`, `featureOrder`,
  `supertypes`, `clauses` and `relationships`.
- The `specializes` edge verb, which this manifest declares (structural, inverse `generalizes`) with the same category and inverse as
  spec-objects-business, so a registry that loads both merges one definition.
- The quire-rs FR-075 `Features` table (`agent-ix/quire-rs#448`, PR #450),
  which reads `Feature | Kind` rows into the record's `featureOrder`.

## Outputs

- Object types `part`, `port`, `connection` and `allocation`, and a
  `construct:` on the existing `interface`, in `manifest.yaml`, all exported.
- TypeSpec models `Part`, `Port`, `Connection`, `ConnectionEnd`,
  `Allocation` and the closed enums `PortDirection` and
  `ConnectionDirection`, and the `Interface` feature members, emitted per
  [FR-002](./FR-002-emitted-json-schemas.md).
- Skeletons `skeletons/part.md`, `port.md`, `connection.md` and
  `allocation.md`.
- Edge verbs `owned_by`, `typed_by`, `connects`, `allocates`, `allocated_to`
  and roles `systems-part`, `systems-port`, `systems-interface`; the verb
  `specializes` on `interface`.
- The `crosses` edge verb for a connection's optional trust-boundary targets,
  specified by [FR-014](./FR-014-connection-crosses-trust-boundary.md).
- The `interface` `features` locator and a `## Features` table in
  `skeletons/interface.md`.

## Behavior

- Each kind's identity SHALL be its artifact `id`. No member is an identity field, so each construct declares `identity: none`.
- `owner`, a connection's ends and an allocation's elements SHALL be reference members, never part of identity.
- `part` SHALL require `owner`, `declaredType` and `multiplicity`.
- `port` SHALL require `owner` (a `systems-part`), `direction` (`in`, `out`, `inout`), `interfaceType` (a `systems-interface`) and `multiplicity`.
- `connection` SHALL require `sourceEnd` and `targetEnd` and `flowDirection` (`source-to-target`, `target-to-source`, `bidirectional`).
- A connection end SHALL be a `ConnectionEnd`: `type`, the port it attaches to (a `systems-port`), required, and `multiplicity`, the multiplicity at that end, optional.
- `allocation` SHALL require `sourceElement` and `targetElement` (a `systems-part`).
- The kind of an allocation's source (a part, a port or an operation) SHALL be enforced by the QSL model `filament.model.systems.allocation/v1` and its binder, not by construct `references`.
- `interface` SHALL declare shape `interface` with `fields` optional, `operations` optional and `featureOrder` required, and no minimum-feature rule.
- An interface's features SHALL be its fields and operations, ordered as one sequence across both by `featureOrder`, which lists the interface's own field and operation names.
- An interface SHALL author its feature order as one table under `## Features` with the columns `Feature | Kind`: one row per declared field (`Kind` `field`) and operation (`Kind` `operation`), row order being the feature order.
- The `interface` object type SHALL extract that table with `features: {from: table_row, under_section: Features, required: true, assert: {columns: [Feature, Kind], min_rows: 1}}`; quire-rs FR-075 lowers the rows into the declaration record's `featureOrder` as the names in row order, which `Interface.json` validates.
- An interface SHALL declare its supertypes as `specializes` relationships to other interfaces: the verb is declared with the same category and inverse as spec-objects-business, `interface` admits `specializes: [interface]`, and the construct declares `supertypes` optional. [FR-141](ix://agent-ix/filament-core-data/FR-141) constrains a supertype reference to the same kind as the type declaring it, raising `CONSTRUCT_TARGET_KIND` otherwise. Every `references` entry a construct in this module declares SHALL name one of [FR-142](ix://agent-ix/filament-core-data/FR-142)'s reference members.
- An interface's `specializes` relationships SHALL lower to the IR member `supertypes`; the filament-core-data extraction frontend owns that lowering, not this module or Quire.
- This manifest declares `specializes` with the same category (structural) and inverse (`generalizes`) as spec-objects-business, so a registry loading both merges one definition. The manifest depends on that module ([FR-003](./FR-003-semantic-manifest-contract.md)), but no file of it is committed here and nothing checks that the two declarations agree.
- The manifest `semantic.mappings` SHALL declare `generalization`, the quire-rs FR-075 `ModelFeature::Generalization` token: without it, `quire validate` refuses an interface's `specializes` relationship with `semantic.feature-not-extractable` naming `generalization` instead of lowering it.
- Every construct SHALL bind `meaning` to `filament.meaning.systems.<kind>/v1`.
- Every construct `references` entry SHALL name only roles the manifest declares, never `*`.
- Each of `part`, `port`, `connection` and `allocation` SHALL author its members as one row of one table under an H2 named for the kind, extracted by one required `table_row` locator asserting the column header and `min_rows: 1`.
- The `connection` table SHALL carry `Source`, `Source Multiplicity`, `Target`, `Target Multiplicity` and `Direction` columns.
- A systems table's first column SHALL NOT be a quire-rs FR-075 model-table key.
- Every skeleton cell that names a declaration SHALL name it by artifact `id`, or name a member of one as `<artifact id>/<member>`.
- Every systems skeleton id SHALL be a word id per [FR-003](./FR-003-semantic-manifest-contract.md) (QSpec #86 TC-197).
- Each systems skeleton SHALL validate with zero errors, its record carrying every FR-152 member of its kind.
- The `connection` object type SHALL admit `carries: [data_classification]` and `crosses: [trust_boundary]` in `allowed_links`, beside `connects` and `realizes_requirement`; [FR-013](./FR-013-connection-carries-data-classification.md) and [FR-014](./FR-014-connection-crosses-trust-boundary.md) specify the edges. Both are relationships and not record keys, so `fields` stays forbidden and `Connection.json` is unchanged.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-007-CON-1 | No systems kind SHALL declare a member beyond QSpec FR-152: for `part`, `port`, `connection` and `allocation` each schema's properties, its required set and its construct's required members are the same set; `Interface` carries exactly the FR-152 features beside its [FR-004](./FR-004-role-schemas.md) keys. | Scope | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-007-AC-1 | Each of the five kinds is an exported object type whose `data_schema` names its model file. | Test |
| FR-007-AC-2 | Each of the `part`, `port`, `connection` and `allocation` schemas accepts a record carrying exactly its FR-152 members, refuses the record missing any one, refuses `fields`, `operations` and `identityFields`, and refuses `{}`; a connection end with a multiplicity validates, an end without its port or with an unknown key fails; the direction enums refuse any value outside their three. | Test |
| FR-007-AC-3 | Each of `part`, `port`, `connection` and `allocation` has exactly one body locator: a required `table_row` under its H2 asserting its columns and `min_rows: 1`, whose first column is not an FR-075 table key. | Test |
| FR-007-AC-4 | The manifest's FR-035 violations name no `construct` path, a `*` reference or an unknown member state is refused, every construct binds its FR-208 meaning id, and every `references` entry names a declared member and only declared roles. | Test |
| FR-007-AC-5 | The declared systems edge verbs and three roles are present, `interface` carries `systems-interface`, and the systems kinds' `allowed_links` use those verbs plus `realizes_requirement` ([FR-010](./FR-010-design-realization-edge.md)); `connection` additionally admits `carries` ([FR-013](./FR-013-connection-carries-data-classification.md)) and `crosses` ([FR-014](./FR-014-connection-crosses-trust-boundary.md)). The verbs take declared roles or `*`, and `realizes_requirement` takes only `FR` and `NFR`. | Test |
| FR-007-AC-6 | Each systems skeleton carries its column header, has an underscore id, and `quire.extract` yields one row with one cell per column, each reference cell an artifact id or `<artifact id>/<member>`. | Test |
| FR-007-AC-7 | `quire validate` on each systems skeleton reports zero errors, and its record, read with `quire extract --semantic` in the fixture corpus, carries every FR-152 member of its kind. | Test |
| FR-007-AC-8 | Renaming a systems skeleton's H2 fails with the required locator missing, and reordering its columns fails with a column mismatch. | Test |
| FR-007-AC-9 | An interface record with only fields, one with only operations, and one with both validates against `Interface.json` with its `featureOrder`; one without `featureOrder` fails; the construct declares `fields` and `operations` optional, `featureOrder` required, and no rule. | Test |
| FR-007-AC-10 | The manifest declares the `specializes` edge type (structural, inverse `generalizes`); `interface` admits `specializes: [interface]`; the construct declares `supertypes` optional; every construct's `references` entry in this module names one of filament-core-data FR-142's reference members; an interface document with a `specializes` relationship extracts that edge with no `disallowed-edge-type` warning, while an `owned_by` relationship draws one. | Test |
| FR-007-AC-11 | The `interface` object type declares the required `features` locator under `Features` asserting `Feature \| Kind` and `min_rows: 1`; the interface skeleton's `## Features` table has one row per operation it declares, in declaration order, each of `Kind` `operation`; `quire validate` on it reports zero errors and its record's `featureOrder` lists those names in row order; removing the section fails with the required locator missing. | Test |
| FR-007-AC-12 | `semantic.mappings` declares `generalization`; extracting an interface skeleton carrying a `specializes` relationship raises no `semantic.feature-not-extractable` diagnostic and yields the `specializes` edge; a manifest copy with `generalization` dropped from `mappings` makes that same extraction raise `semantic.feature-not-extractable` naming `generalization`. | Test |

## Dependencies

- **Upstream**: QSpec FR-152, FR-208 (`agent-ix/quire-specification#86`); filament-core-service FR-035; [FR-002](./FR-002-emitted-json-schemas.md), [FR-003](./FR-003-semantic-manifest-contract.md)
- **Upstream (extraction)**: `agent-ix/quire-rs#446` lowers the systems tables into record keys; `agent-ix/quire-rs#448` lowers the `Features` table into `featureOrder`; the filament-core-data extraction frontend lowers `specializes` into `supertypes`
- **Upstream (vocabulary)**: `agent-ix/filament-core-data#172` defines the IR member names this requirement uses; [FR-141](ix://agent-ix/filament-core-data/FR-141) constrains a supertype reference to the same kind; [FR-142](ix://agent-ix/filament-core-data/FR-142) closes the `references` member vocabulary a construct may name, and every `references` entry this module declares names one of its reference members
