---
id: FR-018
title: "Compliance records of other modules can name a part"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-architecture/FR-007"
    type: depends_on
---
# FR-018: Compliance records of other modules can name a part

## Description

A risk or an incident is often about one part of a system. Those records belong
to other modules, which name what a record can be about by the role
`assessable`. The module SHALL give that role to `part`.

## Behavior

- The manifest SHALL declare the role `assessable`: a record that a control, policy, risk, incident or exception can be about. A module that uses the role declares it with the same body.
- `part` SHALL carry the role, beside `systems-part`. No other type of this module SHALL carry it. A control already protects a `connection` and a `data_sink` by name.
- The role SHALL settle no flow rule: a protected part protects no connection or data sink.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-018-AC-1 | The manifest declares `assessable`, and `part` alone carries it. | Test |
| FR-018-AC-2 | The valid corpus passes unchanged. | Test |

## Dependencies

- FR-007 defines the `part` kind.

## Licensing

Use generic terms only. Do not name or quote paywalled standards.
