---
description: "Numbered StrictDoc requirements stay unchanged; an edit is the next ID linked to the previous one"
paths:
  - "requirements/**/*.sdoc"
  - "**/*.sdoc"
---

# Immutable StrictDoc Requirement IDs

## Requirement

Once a StrictDoc requirement has a number (its `UID`), that requirement SHALL stay as written.

SHALL NOT rewrite, renumber, or delete it. `TITLE`, `STATEMENT`, and relations already on it SHALL stay.

An edit SHALL be a new requirement. The previous requirement SHALL be left unchanged.

## Next Number

The new `UID` SHALL keep the series prefix (`SRS`, `SSS`, `SDD`, `IRS`, `TP`, `TD`).

The number SHALL be one greater than the highest number already used in that series. Gaps SHALL NOT be filled.

`SSS001`, `SSS002`, and `SSS012` are already used. The next software requirement is `SSS013`, including when the text being changed is `SSS002`.

## Link to the Previous Requirement

The new requirement SHALL link to the requirement it replaces. The link SHALL be on the new requirement, so the previous requirement stays unchanged.

```
[REQUIREMENT]
UID: SSS013
TITLE: Contactor trip time
STATEMENT: >>>
The software shall open the contactor within 50 ms when DC bus voltage exceeds the trip threshold.
<<<
RELATIONS:
- TYPE: Parent
  VALUE: SSS012
```

A later edit SHALL extend the chain from the latest requirement. `SSS014` links to `SSS013`. SHALL NOT start a second chain from an earlier UID.

## Code Links to the Latest

Source and tests SHALL cite the latest requirement in the chain: the UID that no newer requirement links to.

When `SSS013` links to `SSS012`, comments SHALL cite `SSS013`:

```c
/* Implements: SSS013 */
```

```c
/* Verifies: SSS013 */
```

The commit message SHALL name `SSS013` on the `Requirements:` line (`git/commit-format.md`). `SSS012` remains in the `.sdoc` file and is reached through the link.

## Traceability

Each numbered requirement remains the text it had when it was numbered. Each successor records which requirement it replaced. The code records the current requirement.
