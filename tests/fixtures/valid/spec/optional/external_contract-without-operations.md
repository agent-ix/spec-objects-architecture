---
id: external_contract_prose
title: "IdentityServiceContract"
type: external_contract
object: external_contract
---
<!-- external_contract authoring template (spec-objects-architecture). Fill
     every section with substantive content. Contract (manifest
     body_extraction asserts):
     - Frontmatter MUST carry id, title, type: external_contract,
       object: external_contract.
     - "## Operations" (H2): one `### <name>` per operation. ExternalContract
       .json requires at least one operation whose `Post:` line names a clause
       declared in this artifact — the guarantee the external party makes.
     - "## Invariants" (H2): one `### <clauseId>` per clause, each owning
       exactly one ```ocl``` fence. ExternalContract.json requires at least
       one clause: this kind exists to pin guarantees.
     - "## Contract" (H2, required): the contract with the EXTERNAL system —
       what it provides/expects, invariants, versioning expectations.
     - "## Provider" (H2, optional): one inline id naming the declaration
       that provides the contract (FR-008).
     - "## Versioning" (H2, optional): the change-signalling policy as a
       one-row table `Scheme | Breaking Change Signal` (FR-008).
     - "## Endpoints" (H2, optional): concrete surface consumed/exposed.
     - "## Behavior" (H2, optional): interaction semantics, failure modes.
     - Boundary: contracts WITHIN the system are `interface` objects;
       this kind is for systems outside it (vendors, peer services whose
       contract this repo does not own).
     - An external contract declares calls and guarantees, not state:
       ExternalContract.json forbids `fields`, so there is no
       "## Properties" section.
     - Keep headings unique per level. -->
# [external_contract_prose] IdentityServiceContract

## Contract

The auth-service consumes the Identity service as its sole source of user
credential validation and user lookup. Identity guarantees: `tenant_id` is the
canonical isolation boundary; user status transitions follow the published
lifecycle; breaking response-shape changes bump the internal API version
header. The auth-service guarantees it never caches credential-validation
verdicts beyond a single request.

## Provider

`identity_service`

## Versioning

| Scheme | Breaking Change Signal |
|---|---|
| header | internal API version header |

## Endpoints

- `POST /auth/internal/authenticate` — validate username/password credentials
- `GET /auth/internal/lookup/{user_id}` — fetch user profile by id

## Behavior

- Credential validation is fail-closed: any non-200 response is treated as a
  rejection; timeouts surface as 503 to the caller, never as auth success.
- User lookups tolerate eventual consistency up to 5 s after a mutation.

