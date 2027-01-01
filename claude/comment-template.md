---
description: "Source comment template for C, C++, Python, and Rust. Records why the code exists, with separate Requirements and Plans links for full traceability."
paths:
  - "**/*.c"
  - "**/*.h"
  - "**/*.cc"
  - "**/*.hh"
  - "**/*.cpp"
  - "**/*.hpp"
  - "**/*.cxx"
  - "**/*.hxx"
  - "**/*.py"
  - "**/*.rs"
---

# Source Comment Template

## Requirement

Use this template when a comment is warranted in C, C++, Python, or Rust. A comment is warranted when the reason for the code is not obvious from the code itself.

This block SHALL also be written when the code completes a TODO checked off in a CURSOR plan, and when the code implements a requirement, even when the purpose of the code is obvious. A requirement is a requirement defined under `reqs/`, such as in a `.sdoc` file, or a requirement line item from a markdown file. A requirement line item is a list item that carries a requirement id. The comment SHALL precede the function or block that implements that TODO or requirement, in each source file where that implementation lives.

Outside those two cases, do not put this block on every function, and do not restate what the code already says.

The comment body is the plain text below, written in that language's comment syntax. Reproduce the lines that apply: same labels, same order, same `Label: value` spelling. Only the language's comment delimiters are added. Skip Purpose, Rationale, Assumptions, Constraints, or Reference when that field does not apply. Do not fill a skipped field with `N/A`. `Requirements` and `Plans` SHALL always appear. They are separate lines. Write `None` when that line has nothing to link.

## Comment block

```text
Purpose: {{why_this_exists}}
Rationale: {{why_this_approach}}
Assumptions: {{what_this_relies_on}}
Constraints: {{limits_that_shaped_this}}
Requirements: {{requirement_link_or_None}}
Plans: {{line}}@plans/{{plan_file}}.md
Reference: {{technical_document}}
```

### Requirements

`Requirements:` SHALL link to each requirement the code implements, or say `None`.

- A link SHALL name the requirement identifier when the requirement has one, then the repository-relative path of the file that defines it. Example: `Requirements: REQ-014 reqs/srs/SRS001.sdoc`
- When the requirement has no identifier, the link SHALL be that repository-relative path.
- When more than one requirement applies, put every link on the same `Requirements:` line, separated by commas.
- When the code implements no requirement, write `Requirements: None`.
- SHALL NOT put a plan path on the `Requirements:` line.

### Plans

Code that documents work from a plan SHALL link as `Plans: <line>@plans/<plan file>.md`. The path is the plan file for that Build.

- `<line>` SHALL be the line number, counted from 1 at the top of the file, of the paragraph in that plan that talks about what this code is documenting.
- When that paragraph spans several lines, use the first line of the paragraph.
- Read the line number from the plan file as it stands in the commit. SHALL NOT omit the line number, and SHALL NOT use a heading anchor, `#L`, or a bare plan path in place of `<line>@plans/<plan file>.md`.
- When more than one paragraph or plan applies, write one `Plans:` line per location.
- When the code does not document work from a plan, write `Plans: None`.
- SHALL NOT put a requirement identifier or a requirements-file path on the `Plans:` line.

### Other references

A technical document, when one applies, gets a `Reference:` line with a repository-relative path to a PDF or another stable technical document (standard, datasheet, or specification), plus a clause or section when one was used. Example: `Reference: docs/storage-api.pdf, clause 4.2`. Repeat that line when more than one document applies. `Reference` SHALL NOT be used for plans or requirements.

The `Requirements:` and `Plans:` lines use the same format as in the commit message (`commit-template.md`).

## C

One `/* */` block SHALL immediately precede the function or the block it explains. Each field line SHALL use a ` * ` leader. `//` SHALL NOT be used for this record.

```c
/*
 * Purpose: Retry the upload once after a dropped connection.
 * Rationale: The storage API closes idle sockets, and a second attempt usually succeeds.
 * Assumptions: The upload is idempotent.
 * Constraints: Only one retry, and only on connection reset.
 * Requirements: REQ-014 reqs/srs/SRS001.sdoc
 * Plans: 12@plans/20261210_205900_upload-retry.md
 * Reference: docs/storage-api.pdf, clause 4.2
 */
void upload_with_retry(void)
{
    /* Implementation */
}
```

## C++

One `/* */` block SHALL immediately precede the declaration or block it explains, so the record stays one comment. Each field line SHALL use a ` * ` leader. `//` SHALL NOT be used for this record.

```cpp
/*
 * Purpose: Retry the upload once after a dropped connection.
 * Rationale: The storage API closes idle sockets, and a second attempt usually succeeds.
 * Assumptions: The upload is idempotent.
 * Constraints: Only one retry, and only on connection reset.
 * Requirements: REQ-014 reqs/srs/SRS001.sdoc
 * Plans: 12@plans/20261210_205900_upload-retry.md
 */
void Uploader::upload_with_retry()
{
    /* Implementation */
}
```

## Python

Python has no block comment, and a docstring is not this record. The record SHALL be consecutive `#` lines, one field per line, with no blank line inside the record, immediately above the function, class, or block it explains.

```python
# Purpose: Retry the upload once after a dropped connection.
# Rationale: The storage API closes idle sockets, and a second attempt usually succeeds.
# Assumptions: The upload is idempotent.
# Constraints: Only one retry, and only on connection reset.
# Requirements: REQ-014 reqs/srs/SRS001.sdoc
# Plans: 12@plans/20261210_205900_upload-retry.md
def upload_with_retry() -> None:
    pass
```

## Rust

For items (`fn`, `struct`, `enum`, `const`, `static`, `mod`, `trait`, `impl`), the record SHALL be a contiguous `///` doc comment, one field per line, with no blank line before the item. `//!` SHALL be used only when the record documents the enclosing module. For a block that is not an item, one `/* */` block SHALL immediately precede it, because `///` would document the next item instead.

```rust
/// Purpose: Retry the upload once after a dropped connection.
/// Rationale: The storage API closes idle sockets, and a second attempt usually succeeds.
/// Assumptions: The upload is idempotent.
/// Constraints: Only one retry, and only on connection reset.
/// Requirements: REQ-014 reqs/srs/SRS001.sdoc
/// Plans: 12@plans/20261210_205900_upload-retry.md
fn upload_with_retry() {
    // Implementation
}
```

## Mandatory Rules

- Comments SHALL explain why the code exists, not simply restate what the code does. The TODO and requirement cases above still use this block when the purpose is obvious.
- Field labels and order SHALL match the comment block above.
- `Requirements` and `Plans` SHALL stay separate. `Requirements` SHALL link to the requirement or say `None`. `Plans` SHALL use `<line>@plans/<plan file>.md`, or `None`.
- `Plans` SHALL NOT be skipped when the code completes a checked-off plan TODO.
- `Requirements` SHALL NOT be skipped when the code implements a requirement.
- `Reference` SHALL be repeated once per technical document. It SHALL NOT cite a plan or a requirement.
- Prompts, model names, and token counts SHALL stay in the commit message (`commit-template.md`), not in source comments.
