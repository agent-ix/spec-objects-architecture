---
id: MAP-T8
title: "Aggregate T8 serial into the fleet count"
type: field_mapping
object: field_mapping
kind: transform
operation: Count the T8 input in a fleet rollup
relationships:
  - {type: maps_from, target: FIELD-T8}
  - {type: maps_to, target: FIELD-TURBINE-AGGREGATE}
  - {type: has_reclassification, target: DECISION-PROPOSED}
---
# [MAP-T8] Aggregate T8 serial into the fleet count
