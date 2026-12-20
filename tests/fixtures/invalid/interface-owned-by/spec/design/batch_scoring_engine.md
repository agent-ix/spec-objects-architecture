---
id: batch_scoring_engine
title: "BatchScoringEngine"
type: interface
object: interface
relationships:
  - target: "quant_scoring_engine"
    type: "specializes"
  - target: "search_service"
    type: "owned_by"
---
# [batch_scoring_engine] BatchScoringEngine

## Contract

```yaml
name: BatchScoringEngine
operations:
  - name: score_batch
    inputs: [request]
    output: Bytes
```

## Operations

### score_batch

Answer one request.

| Param | Type | Multiplicity | Constraints |
|---|---|---|---|
| request | Bytes | 1..1 | nonEmpty |

Returns: Bytes[1..1]

## Features

| Feature | Kind |
|---|---|
| score_batch | operation |
