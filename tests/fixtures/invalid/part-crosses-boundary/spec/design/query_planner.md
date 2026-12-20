---
id: query_planner
title: "QueryPlanner"
type: part
object: part
relationships:
  - target: "BOUND-INTERNET"
    type: "crosses"
  - target: "ix://example-org/example-kb/FR-004"
    type: "realizes_requirement"
  - target: "ix://example-org/example-kb/FR-005"
    type: "realizes_requirement"
  - target: "ix://example-org/example-kb/FR-005"
    type: "segregates_for_requirement"
---
# [query_planner] QueryPlanner

## Part

| Owner | Declared Type | Multiplicity |
|---|---|---|
| search_service | quant_scoring_engine | 1..1 |
