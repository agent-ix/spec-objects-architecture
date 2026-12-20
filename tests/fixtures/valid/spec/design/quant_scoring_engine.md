---
id: quant_scoring_engine
title: "QuantScoringEngine"
type: interface
object: interface
---
# [quant_scoring_engine] QuantScoringEngine

## Contract

```yaml
name: QuantScoringEngine
operations:
  - name: score
    inputs: [request]
    output: Bytes
```

## Operations

### score

Answer one request.

| Param | Type | Multiplicity | Constraints |
|---|---|---|---|
| request | Bytes | 1..1 | nonEmpty |

Returns: Bytes[1..1]

## Features

| Feature | Kind |
|---|---|
| score | operation |
