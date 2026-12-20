---
id: renderer_registry
title: "RendererRegistry"
type: interface
object: interface
---
# [renderer_registry] RendererRegistry

## Contract

```yaml
name: RendererRegistry
operations:
  - name: register
    inputs: [request]
    output: Bytes
```

## Operations

### register

Answer one request.

| Param | Type | Multiplicity | Constraints |
|---|---|---|---|
| request | Bytes | 1..1 | nonEmpty |

Returns: Bytes[1..1]

## Features

| Feature | Kind |
|---|---|
| register | operation |
