---
id: FR-010
title: "Declare the design-realization edge and the design relations"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-architecture/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-architecture/FR-007"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-086"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-058"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-041"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-085"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-084"
    type: "depends_on"
  - target: "ix://agent-ix/quire-cli/spec/functional/FR-041"
    type: "depends_on"
---
# FR-010: Declare the design-realization edge and the design relations

## Description

A design element answers a requirement only if the spec says so in a form a tool can read. The
module SHALL declare, as manifest data, the edge by which a design element realizes a requirement and
the relations that ask each requirement for such an element, so the quire-rs design-element join
([FR-086](ix://agent-ix/quire-rs/spec/functional/FR-086)) reports, per requirement, the parts, connections and ADRs
that realize it and a gap when there are none. The engine knows no name below; this module owns them.

## Inputs

- quire-rs [FR-058](ix://agent-ix/quire-rs/spec/functional/FR-058) `required_relations`,
  quire-rs [FR-041](ix://agent-ix/quire-rs/spec/functional/FR-041) inverse labels and quire-rs FR-086 `design_relations`.
- quire-rs [FR-105](ix://agent-ix/quire-rs/spec/functional/FR-105) `to_require` endpoint tests.
- The `part` and `connection` object types of [FR-007](./FR-007-systems-model-kinds.md).
- The requirement archetypes `FR` and `NFR` and the `ADR` archetype, declared by other modules.

## Outputs

- Edge verb `realizes_requirement` (category `traceability`) in `edge_types`, with
  `inverse: requirement_realized_by`. It is a new verb: the existing `realizes` verb means an
  enterprise capability and is left unchanged.
- `allowed_links` of `part` and `connection` admitting `realizes_requirement: [FR, NFR]`. The targets are
  the requirement archetypes, so a target of any other kind is reported by `quire validate` as
  `disallowed-edge-target` naming the source, the target and its kind, and a target that resolves to no
  document is reported as `dangling-reference` naming the file. An edge to a criterion id of an `FR` or
  `NFR` is a dangling reference only where no `obligations:` source mints that id (see Behavior).
- Two `required_relations` entries and their names at the start of `traceability.design_relations`. [FR-016](./FR-016-segregation-design-relation.md) appends further design relations, so this requirement owns the realization pair only and no total or complete list. The test of FR-010-AC-3 (`tests/test_design_edges.py`, TC-142) must therefore check a prefix of `design_relations` and the membership and fields of the two relations, not an exact list; changing it belongs to the code step.

## Behavior

- The module SHALL declare `realizes_requirement` with its inverse in `edge_types`, so a design
  element authors `realizes_requirement` toward a requirement, and a requirement may author
  `requirement_realized_by` toward the element without editing it (quire-rs FR-041).
- The module SHALL declare these relations, each `direction: incoming`, `edges: [realizes_requirement]`,
  `to: []` and one `to_require` test, with distinct `name` and `check` tokens:
  `fr-has-design-element` (`from: FR`, `check: requirement-without-design`) and
  `nfr-has-design-element` (`from: NFR`, `check: nfr-without-design`).
- The module SHALL list both names, in that order, as the first two entries of `traceability.design_relations`.
- `to` names no kind, because a design element can be a record of a module that builds on this one, such
  as a system or a data pipeline, and Quire reports a `to` kind that no loaded module declares. A kind
  is a design element when its own module lists `realizes_requirement` in its `allowed_links`. An edge
  from any other kind is reported as `disallowed-edge-type`.
- The `to_require` test SHALL be `{field: type, none_of: [...]}` with every object type of this module
  except `part` and `connection`. An edge from one of those types leaves the requirement `uncovered`, and
  the finding names the document and its type. The relations are `incoming`, so it yields neither a
  `kind_mismatch` entry nor a `trace:target-kind-mismatch` finding (quire-rs FR-085-AC-25, FR-086).
- A dangling edge passes no `to_require` test (quire-rs FR-105), so it never satisfies the relation.
- A design element may realize a single acceptance criterion by authoring the edge directly to the
  criterion's own id (no `#fragment`); the join attributes it to the owning requirement and lists the
  criterion id in `realized_criteria` (quire-rs FR-086, FR-058 CR-417). The precondition is a trace
  target named by an `obligations:` source, which mints the criterion ids; in the installed modules
  only spec-artifacts-process declares one. Without it the edge stays dangling and the requirement is
  a gap, so this module declares no such source and relies on the module that does.
- In a corpus where no loaded module declares the kind a relation is `from` (`FR` or `NFR`) and no
  document of that kind exists, each relation SHALL report `trace:undeclared-relation-vocabulary`
  naming that kind (quire-rs FR-058-AC-11). This is the intended outcome: the declaration is live
  only where its kinds exist (either a declaring module or a document of the kind keeps it live,
  quire-rs FR-058-AC-11), and the finding says so. It is advisory and a repository may map the key
  `off` or load the module that declares the kind.
- The relations ship advisory like every FR-058 relation; this module sets no severity.
- The `ADR` archetype is declared by `spec-artifacts-process`, which lists the verb in its
  `allowed_links` with targets `FR` and `NFR`, so an ADR authoring it draws no `disallowed-edge-type`. The
  relation counts the edge by verb, whichever module lists it.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-010-AC-1 | `edge_types` declares `realizes_requirement` with `inverse: requirement_realized_by`, declares no `realizes` key, and merging the manifest with spec-artifacts-iso raises no `DuplicateEdgeType`, leaving the one `realizes` entry iso declares. | Test |
| FR-010-AC-2 | `part` and `connection` admit `realizes_requirement` with targets `FR` and `NFR`, and a part or connection document authoring it toward an `FR` or `NFR` draws no `disallowed-edge-type` or `disallowed-edge-target` warning. | Test |
| FR-010-AC-3 | The manifest declares the two design relations `fr-has-design-element` and `nfr-has-design-element` with the fields stated above, and the first two entries of `design_relations` are those names in that order. The criterion pins no complete list and no count of `required_relations` or of `design_relations`: it holds for any other relation the module declares, so a test of it is a prefix check on `design_relations` and a membership check on `required_relations`, and the module loads under quire-rs without error. | Test |
| FR-010-AC-4 | Over a fixture corpus, `quire relations --json` (and `quire relations --design --json`, which reports the same rows where the CLI release has it) reports an `FR` with a realizing part as `covered` with that part's id and archetype `part`, and an `FR` with none as `uncovered`. | Test |
| FR-010-AC-5 | A requirement that authors `requirement_realized_by` toward a connection is `covered` with that connection in the same run, and a pair authored both ways yields one element. | Test |
| FR-010-AC-6 | An `NFR` realized by an `ADR` is `covered` with the ADR's id and archetype; the same edge authored by a document of another type of this module leaves the `NFR` `uncovered`, with no `kind_mismatch` entry and no `trace:target-kind-mismatch` finding. | Test |
| FR-010-AC-7 | With the architecture repository and the requirements repository loaded as two members through `--repo`, an `FR` in one is `covered` by a part in the other; with the part's repository not loaded, an edge the part authors is not in the corpus and the `FR` is `uncovered` with no `dangling` entry, while an `FR` that authors `requirement_realized_by` toward the unloaded repository is `uncovered` with the reference in `dangling` as authored. | Test |
| FR-010-AC-8 | The `trace:requirement-without-design` and `trace:nfr-without-design` findings are advisory: a corpus whose only faults are those findings stays valid, and mapping a key `off` drops it. | Test |
| FR-010-AC-9 | Loading the module where no loaded module declares kind `FR` or `NFR` and the corpus has no document of that kind yields `trace:undeclared-relation-vocabulary` for each relation naming it and no other finding for that cause, advisory under both postures. | Test |
| FR-010-AC-10 | With a trace target named by an `obligations:` source minting the criterion ids of an `FR`, a part whose edge targets one of them makes that `FR` `covered` with the part in `linked` and, in the `--design` join, the id in `realized_criteria`; without such a source the `FR` is `uncovered` with no `dangling` entry, and the part's edge stays an FR-026 dangling reference. | Test |
| FR-010-AC-11 | A part authoring `realizes_requirement` toward an id no document has fails `quire validate --okf --strict` with `dangling-reference` naming the file and the id, and a part authoring it toward a `part` fails with `disallowed-edge-target` naming the source and target; a corpus of well-formed edges draws neither. | Test |
| FR-010-AC-12 | An `FR` that only a record of another module's type realizes, where that type lists the verb in its `allowed_links`, is `covered` with that record's id and archetype and raises no `requirement-without-design`; with that module not loaded, the relations report no undeclared kind. | Test |
| FR-010-AC-13 | The `none_of` list of both relations is the exported object types of the manifest without `part` and `connection`. | Test |

## Constraints

| ID | Constraint | Type | Validation |
|----|-----------|------|------------|
| FR-010-CON-1 | The declaration SHALL add no object type and no engine behavior: it is `edge_types`, `allowed_links` and `traceability` data only. | Scope | Inspection |

## Dependencies

- **Upstream**: quire-rs [FR-086](ix://agent-ix/quire-rs/spec/functional/FR-086), [FR-058](ix://agent-ix/quire-rs/spec/functional/FR-058), [FR-041](ix://agent-ix/quire-rs/spec/functional/FR-041), [FR-085](ix://agent-ix/quire-rs/spec/functional/FR-085); quire-rs [FR-084](ix://agent-ix/quire-rs/spec/functional/FR-084), [FR-105](ix://agent-ix/quire-rs/spec/functional/FR-105) (Quire CLI 0.60.0); quire-cli [FR-041](ix://agent-ix/quire-cli/spec/functional/FR-041); [FR-007](./FR-007-systems-model-kinds.md)
- **Downstream**: the matrix design column (PLAT-1529); [FR-016](./FR-016-segregation-design-relation.md), which appends the segregation design relations
