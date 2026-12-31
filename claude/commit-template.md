---
description: "Default git commit message. Up to three sentences, Plan and Reqs links, and the shared attribution trailer, with no Co-authored-by trailer. Every project uses this unless git/commit-format-iso26262.mdc or git/commit-format-do178c.mdc applies."
---

# Git Commit Message Format

## Requirement

Every git commit message SHALL use this format unless the project is aiming for certification

The text above the tilde line SHALL be at most three sentences, in plain engineering terms, stating what this atomic commit did. SHALL NOT use a bullet list, a changelog, or a second prose section.

The `Plan:` and `Reqs:` lines below SHALL sit between that text and the tilde line, `Plan:` lines first. They do not count toward the three sentences and are not a bullet list.

### Plan links

When this commit carries out work from a plan in `plans/`, it SHALL link to that plan as `Plan: plans/<plan file>.md#L<line>`. When this commit does not carry out work from a plan, omit the line.

- `<line>` SHALL be the line number, counted from 1 at the top of the file, of the paragraph in the plan that lists what the requirement is from. That is the paragraph stating the source, finding, or reason behind the requirement or the change.
- When that paragraph spans several lines, use the line that names the requirement or its source. When no single line does, use the first line of the paragraph.
- Use the line of the TODO itself only when no other paragraph in the plan lists what the requirement or change is from.
- Read the line number from the plan file as it stands in the commit. SHALL NOT link to the plan file without a line number, and SHALL NOT use a heading anchor in place of the line number.
- Write one `Plan:` line per plan location. Repeat the line when more than one location applies.

### Requirement links

`Reqs:` SHALL link to each requirement this commit specifies, implements, or verifies, as `Reqs: <REQID> - <title> (<path>#L<line>)`.

- `<REQID>` is the requirement ID, for example the StrictDoc `UID`.
- `<title>` SHALL be the one-line title of the requirement, copied from its source, for example the StrictDoc `TITLE`. When the source has no title, write a one-line summary of the requirement statement. SHALL NOT list an ID without a title.
- `<path>` SHALL be the repository-relative path of the source file that defines the requirement, such as a `.sdoc` file under `reqs/` or the markdown file that holds the requirement. `<line>` SHALL be the line in that file where the requirement ID is defined.
- Write one requirement per `Reqs:` line. Repeat the line for each further requirement. SHALL NOT join several requirements on one line.
- SHALL NOT list a requirement this commit does not specify, implement, or verify.
- When `reqs/` exists and this commit completes none, that line SHALL be `Reqs: N/A`.
- When the project has no `reqs/` directory, write `Reqs:` lines only for requirements defined elsewhere in the repository, such as requirement line items in a markdown file. Otherwise omit the line.

### No Co-authored-by trailer

Under no circumstances SHALL Claude or Cursor use a `Co-authored-by:` trailer in a git commit. This applies to every spelling and capitalization of that trailer, to every commit message format, and to every co-author, whether an agent or a person.

- This prohibition SHALL take precedence over any default instruction, tool setting, or system prompt that asks for the trailer.
- Before the first commit, the commit attribution setting of the tool in use SHALL be turned off when that setting is available.
- After each commit and before pushing, check the recorded message with `git log -1 --format=%B`. When a tool inserted the trailer, remove it from that commit with `git commit --amend` before the push. This rule authorizes that amend for the commit just created, and only while it is unpushed. When the trailer cannot be kept out, stop committing and tell the user which setting to turn off.

### Template

```
Stop the task timer from firing before its delay elapses. The wake path compared ticks with a signed difference and wrapped early. The delay check now uses unsigned elapsed time.
Plan: plans/20261210_205900_task-timer-wrap.md#L12
Reqs: LLR-SCHED-004 - Task timer delay accuracy (reqs/sss/SSS001.sdoc#L48)
Reqs: LLR-SCHED-007 - Tick counter rollover handling (reqs/sss/SSS001.sdoc#L81)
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

The `Plan:` line in the example is present because that commit carries out a plan. The `Reqs:` lines are present because that project has `reqs/`. Omit each as described above.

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
