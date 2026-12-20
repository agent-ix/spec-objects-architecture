---
id: CTRL-001
title: "TransportProtection"
type: control
object: control
safeguards: [encrypt-in-transit, anonymize, pseudonymize, validate-before-display]
relationships:
  - target: "NFR-009"
    type: "satisfied_by"
  - target: "planner_to_scoring"
    type: "protects"
  - target: "CONN-PORTAL-LAB"
    type: "protects"
  - target: "SINK-EXPORT"
    type: "protects"
  - target: "SINK-LOG"
    type: "protects"
  - target: "SINK-UI-SCREEN"
    type: "protects"
---
# [CTRL-001] TransportProtection

## Effectiveness

`not_assessed`

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| control_id | UUID | 1..1 | identity |
| effectiveness | String | 1..1 | minLength: 1 |

## Invariants

### TransportIsProtected

```filament
true
```
