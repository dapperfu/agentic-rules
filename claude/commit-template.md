---
description: "Default git commit message. Up to three sentences plus the shared attribution trailer. Every project uses this unless git/commit-format-iso26262.mdc or git/commit-format-do178c.mdc applies."
---

# Git Commit Message Format

## Requirement

Every git commit message SHALL use this format unless the project is aiming for certification

The text above the tilde line SHALL be at most three sentences, in plain engineering terms, stating what this atomic commit did. SHALL NOT use a bullet list, a changelog, or a second prose section.

When the project contains a `reqs/` directory, the line immediately above the tilde line SHALL be `Requirements:` followed by the requirement IDs this commit specifies, implements, or verifies. Separate IDs with commas. IDs only. SHALL NOT list a requirement this commit does not specify, implement, or verify. System-level project requirements SHALL use MIL-STD-498 identifiers such as `SRS001`. A modeling item or system goal MAY use `<NOUN>-<ID>` such as `GOAL-001`. See `strictdoc/requirement-ids.md`. When `reqs/` exists and this commit completes none, that line SHALL be `Requirements: N/A`. When the project has no `reqs/` directory, omit the line.

```
Stop the task timer from firing before its delay elapses. The wake path compared ticks with a signed difference and wrapped early. The delay check now uses unsigned elapsed time.
Requirements: SRS001
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
Prompt: {{verbatim prompt}}
Context: {{brief_description_of_what_this_code_does}}
Justification: {{justification_of_changes}}

ISO 26262 traceability:
- Safety requirements: {{safety_requirement_ids}}
- ASIL: {{asil_level}}
- Work product: {{iso26262_work_product_and_part_clause}}
- Change request: {{change_request_id}}
- Impact analysis: {{impact_on_safety_requirements_and_work_products}}
- Verification: {{test_or_review_ids_that_verify_this_change}}

Technical details:
- Model: {{specific_llm_model}}
- IDE: Claude {{claude_version}}
- Code style: {{language_specific_style_guide}}
- Dependencies: {{key_dependencies}}
- Tokens: {{estimated_tokens_used_for_changes}}
```

The `Requirements:` line in the example is present because that project has `reqs/`. Omit it when `reqs/` is absent.

## Filled fields

Every field SHALL be filled before the commit. A blank or inapplicable field SHALL be `N/A`. Use `UNKNOWN` or `UNASSESSED` when that is the correct value. SHALL NOT leave a `{{...}}` placeholder in the committed message.

- **Safety requirements:** the safety goal, functional, technical, software safety requirement, or unit design IDs this commit specifies, implements, or verifies (ISO 26262-6 bidirectional traceability). `N/A` when the change is not safety related
- **ASIL:** `QM`, `A`, `B`, `C`, or `D` for the highest ASIL among those requirements, with `(decomposed)` when ASIL decomposition per ISO 26262-9 clause 5 applies. `UNASSESSED` when no hazard analysis covers it yet
- **Work product:** the ISO 26262 work product changed, with part and clause, e.g. `Software unit design and implementation, ISO 26262-6:2018 clause 8`
- **Change request:** the change request ID under ISO 26262-8 clause 8 change management
- **Impact analysis:** one sentence on which safety requirements, work products, and verification results this change affects
- **Verification:** the test case, review, or analysis IDs that verify this change, or `PENDING` when verification is still open
- **Prompt:** the verbatim user prompt that produced the change
- **Context:** what this code does
- **Justification:** why the change was made
- **Model:** the model that made the change
- **IDE:** `Claude` plus the Claude version when known. The version SHALL be `N/A` when it is not known
- **Code style:** the language-specific style guide in use
- **Dependencies:** the key dependencies touched or required
- **Tokens:** an integer estimate of tokens used for the changes
