---
id: CONN-DELIVERS
title: Connection Deliveries
type: connection
object: connection
relationships:
  - target: SINK-UI-SCREEN
    type: delivers_to
  - target: PART-SINK-PROCESSOR
    type: delivers_to
  - target: SINK-EXPORT
    type: delivers_to
  - target: SINK-ANALYTICS
    type: delivers_to
  - target: CLASS-PHI
    type: carries
---
# [CONN-DELIVERS] Connection Deliveries

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| planner_query_out | 1..1 | score_query_in | 1..1 | source-to-target |
