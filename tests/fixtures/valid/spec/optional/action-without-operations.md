---
id: action_no_operations
title: "VerifyArtifactChecksum"
type: action
object: action
---
<!-- action authoring template (spec-objects-architecture). Fill every section
     with substantive content. Contract (manifest body_extraction asserts):
     - Frontmatter MUST carry id, title, type: action, object: action.
     - "## Operations" (H2): Action.json admits EXACTLY ONE operation — an
       action that declared two invocations would be a process. The operation
       owns one `### <name>` heading with its parameter table and a `Returns:`
       line where it answers with a value.
     - "## Inputs" (H2, required): every input the action consumes, with type
       and source. It is the human-facing view of the operation's parameter
       table.
     - An action declares one invocation, not data: Action.json forbids
       `fields`, so there is no "## Properties" section.
     - Keep headings unique per level. -->
# [action_no_operations] VerifyArtifactChecksum

## Inputs

- `artifact_id` (uuid) — identifies the uploaded artifact to verify; supplied
  by the `artifact.uploaded` queue message.
- `declared_digest` (hex SHA-256 string) — the digest the uploader claimed;
  read from the artifact's import manifest.
- `content_stream` (bytes) — the stored artifact bytes, streamed from the
  object store so verification never buffers the whole artifact in memory.

