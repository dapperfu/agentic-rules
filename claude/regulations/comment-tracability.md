---
description: "ISO 26262 source-code comment traceability. Apply only when the developer requests ISO 26262 commentation or ISO 26262 source-code comments. Do not apply merely because the project follows ISO 26262."
---

# ISO 26262 Source Code Comment Standard

## Requirement

This rule SHALL apply only when the developer requests ISO 26262 commentation, or asks for ISO 26262 source-code comments. Identifying a project as subject to ISO 26262 is not a request for this comment format. Until that request is made, use the shorter traceability comments in `regulations/iso26262.mdc`.

When this rule applies, every function, safety-relevant code block, register definition, and hardware-specific implementation SHALL be preceded by a structured `/* ... */` comment providing traceability to its engineering basis.

This is a project-level documentation convention supporting ISO 26262 traceability objectives, not a prescribed ISO 26262 comment format.

## Reference-Derived Implementation

When implementation is derived from reference material available in the repository, the following format SHALL be used:

```c
/*
 * Purpose: {{brief_functional_description}}
 * Reference: {{document_part_number_or_pdf_filename}}
 * Revision: {{document_revision}}, {{publication_date}}
 * Location: Section {{section}}, Page {{page}}, Table {{table}}
 * Requirements: {{applicable_requirement_ids}}
 * Safety: {{safety_relevance_and_ASIL}}
 * Rationale: {{implementation_rationale}}
 * Assumptions: {{engineering_assumptions}}
 * Verification: {{test_case_ids_or_verification_method}}
 */
void foo(void)
{
    /* Implementation */
}
```

## Implementation Without Reference Material

When no applicable reference document exists, the comment SHALL provide engineering and functional safety traceability instead:

```c
/*
 * Purpose: {{brief_functional_description}}
 * Requirements: {{applicable_requirement_ids}}
 * Safety: {{safety_relevance_and_ASIL}}
 * Rationale: {{implementation_rationale}}
 * Assumptions: {{engineering_assumptions}}
 * Constraints: {{timing_memory_and_operational_constraints}}
 * Failure behavior: {{failure_handling_and_safe_state}}
 * Verification: {{test_case_ids_or_verification_method}}
 */
void foo(void)
{
    /* Implementation */
}
```

## Example

```c
/*
 * Purpose: Open the contactor during DC bus overvoltage.
 * Requirements: SSS012
 * Safety: Safety-related; ASIL per allocated requirement.
 * Rationale: Prevent continued energization during overvoltage.
 * Assumptions: DC bus voltage measurement is valid.
 * Constraints: Contactor shall open within 100 ms.
 * Failure behavior: Command contactor open on invalid measurement.
 * Verification: Threshold, timing, and fault injection tests.
 */
void contactor_overvoltage_check(void)
{
    /* Implementation */
}
```

The failure behavior in this example is illustrative and would require an approved engineering basis.

## Mandatory Rules

- Comments SHALL use idiomatic project-specific formatting while retaining the traceability fields above.
- Reference document part numbers SHALL take precedence over PDF filenames. Exact filenames SHALL be used as a fallback.
- References SHALL identify the precise section, page, table, figure, or applicable erratum from which the implementation was derived.
- Multiple references SHALL be enumerated individually.
- Requirements SHALL reference existing identifiers in `reqs/`, when available and applicable.
- ASIL classifications SHALL be obtained from approved safety work products, never inferred or invented.
- Unknown information SHALL be marked `UNKNOWN`, `UNASSESSED`, or `N/A`, as appropriate.
- Comments SHALL be updated in the same atomic commit as the associated implementation (`git/commit-atomicity.md`).
- Source code references SHALL agree with the corresponding Git commit references.
- Comments SHALL explain why the code exists, not simply restate what the code does.
- AI prompts, model identifiers, token counts, and development provenance SHALL remain in Git commit messages (`git/commit-format.md`) rather than source code.

## Related Rules

- `regulations/iso26262.mdc`: ISO 26262 software development; shorter `/* Implements: ... */` comments apply until this format is requested
- `git/commit-atomicity.md`: commit the comment with the implementation it describes
- `git/commit-format.md`: requirement IDs on the `Requirements:` line match the IDs in the comment when the project has `reqs/`. Certification commits use the same line in `git/commit-format-iso26262.md`. DO-178C commits use the same line in `git/commit-format-do178c.md`
- `git/commit-format.md`: AI provenance stays in the commit message
