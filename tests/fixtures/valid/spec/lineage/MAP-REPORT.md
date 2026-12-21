---
id: MAP-REPORT
title: "Rename diagnosis for reporting"
type: field_mapping
object: field_mapping
kind: transform
operation: Rename case.diagnosis to report.finding
relationships:
  - {type: maps_from, target: FIELD-DIAGNOSIS}
  - {type: maps_to, target: FIELD-REPORT}
  - {type: via_connection, target: CONN-PORTAL-LAB}
---
# [MAP-REPORT] Rename diagnosis for reporting
