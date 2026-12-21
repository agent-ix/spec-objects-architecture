---
id: MAP-T7
title: "Aggregate T7 serial into the fleet count"
type: field_mapping
object: field_mapping
kind: transform
operation: Count the T7 input in a fleet rollup
relationships:
  - {type: maps_from, target: FIELD-T7}
  - {type: maps_to, target: FIELD-TURBINE-AGGREGATE}
  - {type: has_reclassification, target: DECISION-APPROVED}
---
# [MAP-T7] Aggregate T7 serial into the fleet count
