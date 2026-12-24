---
id: IT-002
title: "Module installs into Quoin with the semantic contract"
type: IT
relationships:
  - target: "ix://agent-ix/spec-objects-architecture/FR-003"
    type: "verifies"
---
# IT-002: Module installs into Quoin with the semantic contract

## Objective

Verify that the Quoin installer accepts the shipped directory, resolves
each schema and its references, derives the package manifest, and lists
the module.

## Target Integration

The system under test is `spec_objects_architecture/` as consumed by a Quoin
that supports the semantic installer (FR-070,
FR-073, FR-075). The integration type is a local CLI invocation over the
filesystem; no network read is involved.

## Preconditions

A Quoin installer that accepts the FR-103 `path_families` and `path_policies`
declarations is on `PATH`. Record the current `quoin module` listing to
restore any prior architecture entry.

The Quoin 0.40.1 installer rejects FR-103 declarations with `QM026`.
This procedure is pending installer support. Direct validation and lineage
queries use Quire CLI 0.58.0 with engine 0.72.0 and explicit module roots.
[PLAT-2488](https://linear.app/agent-ix/issue/plat-2488)

## Inputs

The module directory `spec_objects_architecture/` from this branch, containing
`manifest.yaml`, `schemas/`, and `templates/`.

## Test Procedure

1. Record `quoin module` output before the install.
   - IT-002-SC-01: the listing is captured, including any existing
     `spec-objects-architecture` entry.
2. Run `quoin module install path:<checkout>/spec_objects_architecture`.
   - IT-002-SC-02: exit code 0 and no `semantic.*` diagnostic at `error` severity.
3. Run `quoin module`.
   - IT-002-SC-03: the listing contains `spec-objects-architecture` sourced
     from the path.
4. Inspect the installed module root.
   - IT-002-SC-04: `semantic/package-manifest.json` exists with
     `package.identity` `agent-ix/spec-objects-architecture` and one export per
     `semantic.exports` entry.
5. Restore the prior state unconditionally, whether or not steps 2–4 passed:
   re-install the recorded source and ref, or remove the module if none was
   installed.
   - IT-002-SC-05: `quoin module` equals the recording of step 1.
   - IT-002-SC-06: the restore step runs even when an earlier step failed.

## Expected Results

The install succeeds with exit code 0, the module is listed, the derived
package manifest names all exports in `semantic.exports`, and the prior module state is
restored. The test passes only when every per-step success criterion holds.

## Dependencies

**Upstream**: [FR-003](../functional/FR-003-semantic-manifest-contract.md).
**Downstream**: none.
