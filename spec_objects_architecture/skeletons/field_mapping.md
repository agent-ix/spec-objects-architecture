---
id: mapping_001
title: "Display result code"
type: field_mapping
object: field_mapping
kind: transform
operation: Rename result.code to display.code
relationships:
  - {type: maps_from, target: field_001}
  - {type: maps_to, target: field_002}
---
# [mapping_001] Display result code

Use one mapping per source and target pair. Add `via_connection` for a
connection and `has_reclassification` for an explicit classification
decision that applies to this mapping.
