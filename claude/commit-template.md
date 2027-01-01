---
description: "Default git commit message. Up to three sentences, separate Requirements and Plans lines, plus the shared attribution trailer. Every project uses this unless git/commit-format-iso26262.mdc or git/commit-format-do178c.mdc applies."
---

# Git Commit Message Format

## Requirement

Every git commit message SHALL use this format unless the project is aiming for certification

The text above the tilde line SHALL be at most three sentences, in plain engineering terms, stating what this atomic commit did. SHALL NOT use a bullet list, a changelog, or a second prose section.

`Requirements:` and `Plans:` are separate lines. They SHALL sit between that text and the tilde line, `Requirements:` first, then `Plans:`. They do not count toward the three sentences and are not a bullet list. Both lines SHALL always be present.

### Requirements

The `Requirements:` line SHALL link to each requirement this commit specifies, implements, or verifies. When this commit specifies, implements, or verifies none, that line SHALL be `Requirements: None`.

- A link SHALL name the requirement identifier when the requirement has one, then the repository-relative path of the file that defines it. Example: `Requirements: LLR-SCHED-004 reqs/sss/SSS001.sdoc`
- When the requirement has no identifier, the link SHALL be that repository-relative path.
- When more than one requirement applies, put every link on the same `Requirements:` line, separated by commas.
- SHALL NOT list a requirement this commit does not specify, implement, or verify.
- SHALL NOT put a plan path on the `Requirements:` line.

### Plans

When this commit carries out work described in a plan under `plans/`, the `Plans:` line SHALL be `Plans: <line>@plans/<plan file>.md`.

- `<line>` SHALL be the line number, counted from 1 at the top of the file, of the paragraph in that plan that talks about what this commit is about.
- When that paragraph spans several lines, use the first line of the paragraph.
- Read the line number from the plan file as it stands in the commit. SHALL NOT omit the line number, and SHALL NOT use a heading anchor, `#L`, or a bare plan path in place of `<line>@plans/<plan file>.md`.
- When more than one paragraph or plan applies, write one `Plans:` line per location.
- When this commit does not carry out work from a plan, that line SHALL be `Plans: None`.
- SHALL NOT put a requirement identifier or a requirements-file path on the `Plans:` line.

### Template

```
Stop the task timer from firing before its delay elapses. The wake path compared ticks with a signed difference and wrapped early. The delay check now uses unsigned elapsed time.
Requirements: LLR-SCHED-004 reqs/sss/SSS001.sdoc
Plans: 12@plans/20261210_205900_task-timer-wrap.md
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
Prompt: {{verbatim prompt}}
Context: {{brief_description_of_what_this_code_does}}
Justification: {{justification_of_changes}}

Technical details:
- Model: {{specific_llm_model}}
- IDE: Claude {{claude_version}}
- Code style: {{language_specific_style_guide}}
- Dependencies: {{key_dependencies}}
- Tokens: {{estimated_tokens_used_for_changes}}
```

When the commit has no requirement, write `Requirements: None`. When the commit does not carry out a plan, write `Plans: None`.

## Filled fields

Every field SHALL be filled before the commit. A blank or inapplicable field SHALL be `N/A`. Use `UNKNOWN` or `UNASSESSED` when that is the correct value. SHALL NOT leave a `{{...}}` placeholder in the committed message.

- **Prompt:** the verbatim user prompt that produced the change
- **Context:** what this code does
- **Justification:** why the change was made
- **Model:** the model that made the change
- **IDE:** `Claude` plus the Claude version when known. The version SHALL be `N/A` when it is not known
- **Code style:** the language-specific style guide in use
- **Dependencies:** the key dependencies touched or required
- **Tokens:** an integer estimate of tokens used for the changes
