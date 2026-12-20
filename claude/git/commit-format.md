---
description: "Git commit message format with technical attribution"
---

# Git Commit Message Format

## Requirement

All git commit messages SHALL follow this format:

1. First line: Brief one-liner summary
2. Blank line
3. List of changes (each prefixed with `- `)
4. Blank line
5. When the project contains StrictDoc requirements, a `Requirements:` section (see below). Omit this step when the project has no `.sdoc` requirements.
6. Blank line, only when step 5 is present
7. Separator line with exactly 5 dashes: `-----`
8. Technical attribution section

## StrictDoc Requirements Section

Once StrictDoc requirements exist, this section SHALL appear after the change list and before `-----`. It is additional to the technical attribution below. Prompt, context, justification, model, IDE, and token estimate stay as specified.

```
Requirements:
- Implements SSS012: The software shall open the contactor within 100 ms when DC bus voltage exceeds the trip threshold.
```

The paired rules `git/commit-requirement-ids.md` and `requirements-strictdoc/commit-requirement-ids.md` define the roles, the `None` case, and how the lines are written.

## Technical Attribution Format

```
Prompt: {{prompt}}
Context: {{brief_description_of_what_this_code_does}}
Justification: {{justification_of_changes}}

Technical details:
- Model: {{specific_llm_model}}
- IDE: Claude {{claude_version}}
- Generation method: AI-assisted pair programming
- Code style: {{language_specific_style_guide}}
- Dependencies: {{key_dependencies}}
- Tokens: {{estimated_tokens_used_for_changes}}
```
