---
id: pump_monitor
title: "pump_monitor"
type: part
object: part
software_safety_class: class-1
software_safety_class_assigned_by: Ada Example
software_safety_class_rationale: Same rigour as its owner.
relationships:
  - target: "pump_controller"
    type: "owned_by"
---
# [pump_monitor] pump_monitor

## Part

| Owner | Declared Type | Multiplicity |
|---|---|---|
| search_service | quant_scoring_engine | 1..1 |
