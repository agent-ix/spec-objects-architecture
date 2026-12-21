---
id: CLASS-TURBINE-ID
title: "Turbine identifier"
type: data_classification
object: data_classification
characteristics: [industrial:turbine_identifier]
---
# [CLASS-TURBINE-ID] Turbine identifier

## Handling

Retain the device serial in the historian.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| classification_id | UUID | 1..1 | identity |
| level | String | 1..1 | minLength: 1 |
