---
id: identity_service
title: "IdentityService"
type: part
object: part
relationships:
  - target: "ix://example-org/example-kb/scoring_engine"
    type: "realizes_requirement"
  - target: "ix://example-org/example-kb/FR-001-AC-1"
    type: "realizes_requirement"
---
# [identity_service] IdentityService

## Part

| Owner | Declared Type | Multiplicity |
|---|---|---|
| search_service | quant_scoring_engine | 1..1 |
