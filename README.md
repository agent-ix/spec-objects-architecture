# spec-objects-architecture

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

> Filament Module: tier-2 architecture ObjectTypes (api_endpoint, data_schema, queue, action, ui_component, rate_limit, interface, external_contract, extension_point, binary_format, part, port, connection, allocation)

This is an Agent-IX Filament module loaded by [`quire-cli`](https://github.com/agent-ix/quire-cli) and [`quoin`](https://github.com/agent-ix/quoin). It provides tier-2 embedded `object_types` — a `manifest.yaml` plus per-kind authoring `skeletons/` used to author and validate Markdown spec artifacts.

## Installing quire-cli

`@agent-ix` packages are published to public npm. Install the CLI globally:

```bash
npm install -g @agent-ix/quire-cli
```

See https://github.com/agent-ix/quire-cli#install for details.

## Install this module via npm

This module is also published as a config-only npm package: `@agent-ix/spec-objects-architecture`.
The package root **is** the Filament module (`manifest.yaml` + schemas/skeletons),
so it works directly as a `--module` target or via quoin's `package:` source.

```bash
npm install @agent-ix/spec-objects-architecture
```

```bash
# quoin — resolve the module from npm by name
quoin plugin install package:@agent-ix/spec-objects-architecture

# or point any tool at the installed package root
quire validate spec/**/*.md --module node_modules/@agent-ix/spec-objects-architecture
```

## Object types provided

| Object | `type:` | Description |
|:-------|:--------|:------------|
| API endpoint | `api_endpoint` | An HTTP endpoint surface: a required `Endpoint` section describing what it does plus its method/path routes, and an optional `2. API Contract` section for request/response/auth detail. |
| Data schema | `data_schema` | A JSON-shaped record defined by a required `Schema` section holding a JSON Schema (draft 2020-12) code block. |
| Queue | `queue` | A message queue defined by a required `Message Format` section holding an example JSON message payload (or its schema). |
| Action | `action` | A discrete action/task defined by a required `Inputs` section listing every input it consumes, with type and source. |
| UI component | `ui_component` | A frontend component defined by a required `Props` section enumerating every prop with name, type, and behavior. |
| Rate limit | `rate_limit` | A throttling policy defined by a required `Thresholds` section listing the concrete limits, windows, and the response when a limit is exceeded. |
| Interface | `interface` | A language-neutral operations contract *within* the system, defined by a required `Contract` section holding a YAML code block (name, types, operations, invariants), and a required `Features` table (`Feature \| Kind`) ordering its fields and operations. |
| External contract | `external_contract` | A contract with a system *outside* this one, with a required `Contract` section plus optional `Endpoints` and `Behavior` sections for the consumed/exposed surface and interaction semantics. |
| Extension point | `extension_point` | First-class pluggability: a required `Contract` section naming the interface it exposes, plus optional `Registration` and `Stability` sections for discovery and compatibility guarantees. |
| Binary format | `binary_format` | A persisted binary layout defined by a required `Layout` section holding a YAML code block of record types with per-field name/offset/size/type/endianness. |
| Part | `part` | A systems-model part (QSpec FR-152): one row of a required `Part` table naming its owner, declared type and multiplicity. |
| Port | `port` | A port of a part: one row of a required `Port` table naming its owning part, direction (`in`/`out`/`inout`), interface and multiplicity. |
| Connection | `connection` | A link between two ports: one row of a required `Connection` table naming its source and target ports, the optional multiplicity at each end, and its flow direction. |
| Allocation | `allocation` | An allocation of an element to a part: one row of a required `Allocation` table naming the source element (an artifact id, or `<artifact id>/<member>` for an operation) and the target part. |

## How this module is used

### With quoin (recommended)

Install this module as a plugin, then author and review spec artifacts:

```bash
quoin plugin install path:../spec-objects-architecture
quoin catalog list
quoin write . --types api_endpoint,data_schema
quoin review
```

See [quoin](https://github.com/agent-ix/quoin) for details.

### With quire-cli directly

Point `quire` at this module's package directory to fetch a skeleton, validate documents, or extract a document's structured body:

```bash
quire schema api_endpoint --module ./spec_objects_architecture
quire validate spec/**/*.md --module ./spec_objects_architecture
quire extract spec/upload-artifact.md --module ./spec_objects_architecture
```

See [quire-cli#usage-instructions](https://github.com/agent-ix/quire-cli#usage-instructions) for details.

## Contract assets

- `typespec/main.tsp` is the only definition of the types: each declaration
  record, its fields, operations, clauses, systems models and typed record
  keys. It builds on `@agent-ix/semantic-core` and never redeclares its
  grammar items.
- `spec_objects_architecture/schemas/` holds the JSON Schemas the official
  `@typespec/json-schema` emitter writes from it (`make schemas`). Never edit
  them by hand; `make schemas-check` fails when they drift from the source.
- `spec_objects_architecture/manifest.yaml` is written by hand: the semantic
  block, the fifteen exported object types, the edge types, roles, required
  and design relations, construct declarations and Markdown extraction
  locators.
- `spec_objects_architecture/skeletons/` contains one starter Markdown
  artifact per exported type, plus a `<type>.sysml.md` alternate Properties
  form for `data_schema`, `queue` and `ui_component`.

## Development

The tooling is the official TypeSpec compiler for the types and Rust for the
tests. There is no Python.

```bash
make install        # npm ci: TypeSpec compiler, JSON Schema emitter, semantic-core
make schemas        # emit spec_objects_architecture/schemas/ from typespec/main.tsp
make modules        # npm ci in tools/: the pinned Quire CLI and upstream modules
make test           # cargo test: strict Quire validation of tests/fixtures
make lint           # schemas-check, cargo fmt --check, clippy
make pack           # npm pack --dry-run
```

`cargo test` runs five suites over `tests/fixtures/`. `corpus` validates the
synthetic corpus in `valid/` (one member, `example-org/example-kb`) with
`quire validate --okf --strict` and expects no findings; each case in
`invalid/<case>/` replaces or adds a few of those files and must raise every
diagnostic its `expected-diagnostic.txt` names. `skeletons` checks that every
exported type ships a skeleton, that each validates alone and in the corpus,
and that each `<type>.sysml.md` validates in place of its table form.
`records` checks what `quire extract --semantic` reads from the valid corpus.
`relations` checks what `quire relations --json` reports for the design,
segregation, data-flow and delivery relations, and the opt-in checks a
`--severity` override enables. `manifest` checks that an edited manifest copy
with an unknown `semantic` key is refused at load and that an interface's
`specializes` relationship needs the `generalization` mapping. The upstream modules the corpus loads
(spec-artifacts-iso, spec-artifacts-process, spec-objects-business,
spec-objects-safety, spec-objects-security) and the Quire CLI are pinned in
`tools/package.json`. The Cargo package is test-only: it is never published
and is not in the npm package.

To add a rule, add the document to `valid/` if it needs one, then one
`invalid/<case>/` holding only the changed file and the diagnostic it must
raise. CI (`.github/workflows/ci.yml`) runs the same targets and is
dispatched manually.
