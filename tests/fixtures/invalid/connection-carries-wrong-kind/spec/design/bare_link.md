---
id: bare_link
title: "bare_linkConnection"
type: connection
object: connection
relationships:
  - target: "scoring_engine"
    type: "carries"
---
# [bare_link] bare_linkConnection

## Connection

| Source | Source Multiplicity | Target | Target Multiplicity | Direction |
|---|---|---|---|---|
| planner_query_out | 1..1 | score_query_in | 1..1 | source-to-target |
