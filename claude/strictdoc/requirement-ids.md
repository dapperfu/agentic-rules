---
description: "System-level requirements use MIL-STD-498 nomenclature. Modeling items and system goals may use NOUN-ID."
paths:
  - "reqs/**/*.sdoc"
  - "**/*.sdoc"
---

# Requirement ID Nomenclature

## Requirement

All system-level project requirements SHALL be written with MIL-STD-498 nomenclature.

Individual modeling items and system goals MAY be specified using `<NOUN>-<ID>`.

## System-level requirements

System-level project requirements SHALL use MIL-STD-498 document and requirement identifiers:

- System Requirements: `SRS001`, `SRS002`
- Software Requirements: `SSS001`, `SSS002`
- Design Documents: `SDD001`, `SDD002`
- Interface Requirements: `IRS001`, `IRS002`
- Test Plans: `TP001`, `TP002`
- Test Descriptions: `TD001`, `TD002`

A system-level requirement SHALL keep that series prefix and a three-digit number. SHALL NOT replace a system-level identifier with a `<NOUN>-<ID>` name.

## Modeling items and system goals

An individual modeling item or a system goal MAY use `<NOUN>-<ID>`:

- `GOAL-001`
- `MODEL-012`
- `TIMER-003`

`<NOUN>` SHALL be an uppercase noun that names the goal or model. `<ID>` SHALL be a zero-padded number in that noun's series.

A `<NOUN>-<ID>` item SHALL NOT stand in for a system-level project requirement. Trace a goal or model to the MIL-STD-498 requirement it supports when that requirement exists.

## Commit and comment citations

The commit-message `Requirements:` line and the source-comment `Reference` line SHALL cite the identifier as written: a MIL-STD-498 ID for a system-level requirement, or `<NOUN>-<ID>` for a modeling item or system goal.
