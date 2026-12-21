---
id: CONN-PORTAL-LAB
title: "PortalLabConnection"
type: connection
object: connection
relationships:
  - {type: scopes_field_lineage, target: FIELD-DIAGNOSIS}
  - target: "CLASS-PHI"
    type: "carries"
  - target: "CLASS-PUBLIC"
    type: "carries"
  - target: "BOUND-INTERNET"
    type: "crosses"
  - target: "ix://example-org/example-kb/FR-002"
    type: "realizes_requirement"
---
# [CONN-PORTAL-LAB] PortalLabConnection

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| planner_query_out | 1..1 | score_query_in | 1..1 | source-to-target |
