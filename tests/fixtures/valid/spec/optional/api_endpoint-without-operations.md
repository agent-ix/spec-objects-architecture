---
id: api_endpoint_no_operations
title: "ArtifactUploadEndpoint"
type: api_endpoint
object: api_endpoint
---
<!-- api_endpoint authoring skeleton (spec-objects-architecture). Fill every
     section with substantive content. Contract (manifest body_extraction
     asserts):
     - Frontmatter MUST carry id, title, type: api_endpoint, object: api_endpoint.
     - "## Operations" (H2): one `### <name>` per operation, an optional
       `| Param | Type | Multiplicity | Constraints |` table, a `Returns:`
       line where the operation answers with a value, and optional
       `Pre:`/`Post:` lines naming clause ids declared in this artifact.
       ApiEndpoint.json requires at least one operation that returns.
     - "## Endpoint" (H2, required): what the endpoint does and why.
     - "## Routes" (H2, optional): the concrete routes as one table
       `Method | Path | Operation`, one row per route. Each `Operation` cell
       names an operation declared under "## Operations" (FR-008).
     - "## 2. API Contract" (H2, optional): request/response detail; the
       numbered heading text "2. API Contract" is matched verbatim.
     - An endpoint declares operations, not data: ApiEndpoint.json forbids
       `fields`, so there is no "## Properties" section.
     - Keep headings unique per level. -->
# [api_endpoint_no_operations] ArtifactUploadEndpoint

## Endpoint

`POST /artifacts` accepts a binary artifact upload together with a declared
SHA-256 digest and persists the artifact to the store once the computed
digest matches the declared digest. Mismatches are rejected before anything
is written.

## 2. API Contract

- Request: `multipart/form-data` with parts `content` (artifact bytes) and
  `digest` (hex-encoded SHA-256 of the content part).
- Response `201 Created`: JSON body `{"artifact_id": "...", "digest": "..."}`.
- Response `422 Unprocessable Entity`: digest mismatch; the body carries the
  declared and computed digest pair.
- Auth: bearer token carrying the `artifacts:write` scope.

