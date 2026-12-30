---
id: FR-003
title: "Declare the semantic-module contract in the manifest"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-architecture/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-architecture/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-070"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-073"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-069"
    type: "depends_on"
---
# FR-003: Declare the semantic-module contract in the manifest

## Description

`spec_objects_architecture/manifest.yaml` SHALL carry the quoin FR-070
`semantic` block and reference every exported object type's emitted schema by
path (quoin FR-073). Quire SHALL validate declaration records against those
schemas when it loads the module directory.

## Inputs

- The emitted schemas of [FR-002](./FR-002-emitted-json-schemas.md).

## Outputs

- `manifest.yaml` with a `semantic` block, and reference-form
  `data_schema` on every exported object type.

## Behavior

- The manifest `semantic` block SHALL carry exactly these keys and values. `contract_version` is `1.0.0`, `package` is `agent-ix/spec-objects-architecture`, and `exports` lists every object type that ships a schema. `imports` is `{}`, `targets` is `[json-schema, markdown]`, and `mappings` is `[typed-table, sysml-fence, ocl-clause, generalization, relationships, record-sections]`. `compatibility_posture` is `strict` and `legacy_forms` is `warning`.
- The manifest's top-level `depends_on`, apart from the `semantic` block, SHALL list `spec-artifacts-iso` at `^0.3.0`, `spec-artifacts-process` at `^0.3.0` and `spec-objects-business` at `^0.12.0`, and no other module. `spec-artifacts-iso` declares the relation verbs and roles this manifest links with, and the `FR` and `NFR` types. `spec-artifacts-process` declares the `ADR` type and the `satisfies` verb. `spec-objects-business` declares the `process`, `entity`, `aggregate_root`, `event` and `enumeration` types this manifest links to.
- `spec-objects-security` SHALL NOT appear in `depends_on`, because it depends on this module. It is a co-installed module: a registry that loads it resolves this manifest's links to its types. A relation report over this module needs it loaded as well, because five `required_relations` entries read record keys that only its types declare.
- `compatibility_posture` SHALL be `strict`, because the frontmatter id pattern and the required interface `## Features` table refuse artifacts that lack them; `additive` would misstate that, and `declared-lossy` names lossy mappings, which this module declares none of.
- `semantic.exports` SHALL name all seventeen object types in this order. The sequence is `api_endpoint`, `data_schema`, `data_sink`, `data_field`, `field_mapping`, `queue`, `action`, `ui_component`, `interface`, `external_contract`, `extension_point`, `binary_format`, `rate_limit`, `part`, `port`, `connection`, and `allocation`.
- No exported object type SHALL carry an inline `data_schema`.
- The `schema_json` code-block locator on `data_schema`, the `message_schema` locator on `queue`, the `contract_yaml` locator on `interface`, and the `layout_yaml` locator on `binary_format` SHALL stay in place, so the untyped fence text continues to be yielded beside the semantic record ([FR-006](./FR-006-architecture-lowerings.md) states what each lowers to).
- A refused schema drops the object type that declares it. A refused manifest drops the module's object types.
- Quire SHALL refuse a manifest with an unknown `semantic` key and name that key in its diagnostic.
- If handed the reference-form `data_schema` values verbatim, the Filament snapshot path SHALL refuse each value with `semantic.data-schema-unresolved-reference` at error severity and emit no object-type node. quire-rs FR-069 leaves schema resolution to the registry owner (`agent-ix/filament-core-service#23`). The same schemas resolved into the snapshot are accepted.
- When Quoin's installer supports the FR-103 path declarations, the manifest SHALL install through `quoin module install path:<module dir>` with no `semantic.*` error diagnostic.
- When the install has completed, `quoin module` SHALL list `spec-objects-architecture`.
- If Quoin or Quire rejects a malformed manifest, then this module SHALL correct the manifest or schemas while preserving the contract keys and `$id` rules.
- An object artifact's frontmatter `id` SHALL match `^[A-Za-z][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*$`: it starts with a letter and permits nonempty hyphen-separated segments. This admits established artifact ids such as `IF-001` without renaming cross-repository references. Semantic type and member names remain governed by the core `Identifier` grammar.
- `typespec/main.tsp` SHALL state the pattern once, as the scalar `ObjectId`; the emitted `ObjectFrontmatter.json` is the frontmatter record every object type shares, requiring `id` (an `ObjectId`), `title` and `type`.
- Every object type's `id` locator SHALL be the shared `frontmatter_field` locator carrying `regex: ^([A-Za-z][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*)$` and `required: true`, so an empty, leading, trailing or doubled hyphen segment yields no value and Quire refuses the artifact because its `id` does not match the pattern.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-003-CON-1 | The `semantic` block SHALL contain no key outside the admitted list. Quire's loader refusal of an unknown key is verified here (FR-003-AC-6); Quoin's refusal is the neighbour's own obligation (quoin FR-070) and is assumed, evidenced only by the clean install of [IT-002](../integration/IT-002-quoin-module-install.md). | Compatibility | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-003-AC-1 | The loaded `semantic` block contains the eight specified keys and values, including the seventeen object-type names in the specified export order. | Inspection |
| FR-003-AC-4 | `quire validate` loads the module beside its upstream modules and validates each [FR-005](./FR-005-executable-skeletons.md) template with no `semantic.*` load failure, and the strict validation of the fixture corpus registers every exported object type. | Test |
| FR-003-AC-5 | With a compatible installer, `quoin module install path:<module dir>` exits zero and `quoin module` lists `spec-objects-architecture`. The previously installed entry is restored afterwards. See the installer prerequisite in [IT-002](../integration/IT-002-quoin-module-install.md). | Demonstration |
| FR-003-AC-6 | A manifest copy whose `semantic` block gains a key `foo` is refused by Quire's loader naming `foo`. | Test |
| FR-003-AC-8 | The module uses reference-form `data_schema` values. Quire [FR-069-AC-7](ix://agent-ix/quire-rs/spec/functional/FR-069) verifies that the Filament snapshot path rejects a raw schema reference and accepts the resolved schema with semantic context. | Analysis |
| FR-003-AC-9 | `ObjectId.json` carries the pattern `^[A-Za-z][A-Za-z0-9_]*(?:-[A-Za-z0-9_]+)*$`, `ObjectFrontmatter.json` requires `id` (by `$ref` to it), `title` and `type`, and every object type's `id` locator carries the equivalent capturing regex and `required: true`; every shipped template and fixture frontmatter validates against `ObjectFrontmatter.json`; the same template validates with underscore and hyphenated ids, while a doubled hyphen is refused because its `id` does not match the pattern. | Test |
| FR-003-AC-10 | The manifest's `depends_on` is exactly the three entries above. With only this module named and the upstream modules installed on the module path, `quire relations` loads the declared dependencies and reports no unknown edge type for this module, and the only link targets of this module it cannot resolve are types of `spec-objects-security`. With `spec-objects-security` named as well, `quire relations` succeeds and reports no unknown name for this module. | Test |

## Dependencies

- Quire CLI 0.60.0 with engine 0.73.1 loads the FR-103 path declarations and the endpoint tests of [FR-010](./FR-010-design-realization-edge.md) through explicit module roots. Quoin installer support for those declarations is tracked in [PLAT-2488](https://linear.app/agent-ix/issue/plat-2488).
- The upstream test `filament_snapshot_reference_form_is_refused` exercises both snapshot input forms. This module checks that its manifest supplies schema references.
- **Upstream**: [FR-001](./FR-001-module-manifest-activates.md), [FR-002](./FR-002-emitted-json-schemas.md); quoin FR-070/FR-073 (`ix://agent-ix/quoin/FR-070`, `ix://agent-ix/quoin/FR-073`); quire-rs FR-069 (`ix://agent-ix/quire-rs/FR-069`)
- **Downstream**: [FR-005](./FR-005-executable-skeletons.md), [FR-006](./FR-006-architecture-lowerings.md), [IT-002](../integration/IT-002-quoin-module-install.md)
