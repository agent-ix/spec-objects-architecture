---
id: failover_on_controller
title: "failover_on_controller"
type: allocation
object: allocation
relationships:
  - target: "NFR-002"
    type: "allocates"
  - target: "pump_controller"
    type: "allocated_to"
---
# [failover_on_controller] failover_on_controller

## Allocation

| Source | Target |
|---|---|
| quant_scoring_engine/score | pump_controller |
