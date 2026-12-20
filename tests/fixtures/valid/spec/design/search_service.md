---
id: search_service
title: "SearchService"
type: interface
object: interface
---
# [search_service] SearchService

## Contract

```yaml
name: SearchService
operations:
  - name: search
    inputs: [request]
    output: Bytes
```

## Operations

### search

Answer one request.

| Param | Type | Multiplicity | Constraints |
|---|---|---|---|
| request | Bytes | 1..1 | nonEmpty |

Returns: Bytes[1..1]

## Features

| Feature | Kind |
|---|---|
| search | operation |
