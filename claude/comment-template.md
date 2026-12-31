---
description: "Source comment template for C, C++, Python, and Rust. Records why the code exists, with a Plan link to the originating line and a Reqs link to each requirement."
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

The comment body is the plain text below, written in that language's comment syntax. Reproduce the lines that apply: same labels, same order, same `Label: value` spelling. Only the language's comment delimiters are added. Skip a field that does not apply. Do not fill a skipped field with `N/A`. `Plan` SHALL NOT be skipped when the code completes a plan TODO. `Reqs` SHALL NOT be skipped when the code implements a requirement.

## Comment block

```text
Purpose: {{why_this_exists}}
Rationale: {{why_this_approach}}
Assumptions: {{what_this_relies_on}}
Constraints: {{limits_that_shaped_this}}
Plan: {{plan_file}}#L{{line}}
Reqs: {{REQID}} - {{title}} ({{requirements_file}}#L{{line}})
Reference: {{technical_document}}
```

### Plan links

Code written for a plan SHALL link to that plan as `Plan: plans/<plan file>.md#L<line>`. The path is the plan file for that Build. This line is required whether or not the TODO carries a requirement id. Example: `Plan: plans/20261210_205900_upload-retry.md#L12`

- `<line>` SHALL be the line number, counted from 1 at the top of the file, of the paragraph in the plan that lists what the requirement is from. That is the paragraph stating the source, finding, or reason behind the requirement or the change.
- When that paragraph spans several lines, use the line that names the requirement or its source. When no single line does, use the first line of the paragraph.
- Use the line of the TODO itself only when no other paragraph in the plan lists what the requirement or change is from.
- Read the line number from the plan file as it stands in the commit. SHALL NOT link to the plan file without a line number, and SHALL NOT use a heading anchor in place of the line number.
- Write one `Plan:` line per plan location. Repeat the line when more than one location applies.

### Requirement links

`Reqs:` SHALL link to each requirement the code implements, as `Reqs: <REQID> - <title> (<path>#L<line>)`. Example: `Reqs: REQ-014 - Upload retry after connection reset (reqs/srs/SRS001.sdoc#L48)`

- `<REQID>` is the requirement ID, for example the StrictDoc `UID`.
- `<title>` SHALL be the one-line title of the requirement, copied from its source, for example the StrictDoc `TITLE`. When the source has no title, write a one-line summary of the requirement statement. SHALL NOT list an ID without a title.
- `<path>` SHALL be the repository-relative path of the source file that defines the requirement, such as a `.sdoc` file under `reqs/` or the markdown file that holds the requirement. `<line>` SHALL be the line in that file where the requirement ID is defined.
- Write one requirement per `Reqs:` line. Repeat the line for each further requirement. SHALL NOT join several requirements on one line.

### Other references

A technical document, when one applies, gets a `Reference:` line with a repository-relative path to a PDF or another stable technical document (standard, datasheet, or specification), plus a clause or section when one was used. Example: `Reference: docs/storage-api.pdf, clause 4.2`. Repeat that line when more than one document applies. `Reference` SHALL NOT be used for plans or requirements.

The `Plan:` and `Reqs:` lines use the same format as in the commit message (`commit-template.md`).

## C

One `/* */` block SHALL immediately precede the function or the block it explains. Each field line SHALL use a ` * ` leader. `//` SHALL NOT be used for this record.

```c
/*
 * Purpose: Retry the upload once after a dropped connection.
 * Rationale: The storage API closes idle sockets, and a second attempt usually succeeds.
 * Assumptions: The upload is idempotent.
 * Constraints: Only one retry, and only on connection reset.
 * Plan: plans/20261210_205900_upload-retry.md#L12
 * Reqs: REQ-014 - Upload retry after connection reset (reqs/srs/SRS001.sdoc#L48)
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
 * Plan: plans/20261210_205900_upload-retry.md#L12
 * Reqs: REQ-014 - Upload retry after connection reset (reqs/srs/SRS001.sdoc#L48)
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
# Plan: plans/20261210_205900_upload-retry.md#L12
# Reqs: REQ-014 - Upload retry after connection reset (reqs/srs/SRS001.sdoc#L48)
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
/// Plan: plans/20261210_205900_upload-retry.md#L12
/// Reqs: REQ-014 - Upload retry after connection reset (reqs/srs/SRS001.sdoc#L48)
fn upload_with_retry() {
    // Implementation
}
```

## Mandatory Rules

- Comments SHALL explain why the code exists, not simply restate what the code does. The TODO and requirement cases above still use this block when the purpose is obvious.
- Field labels and order SHALL match the comment block above.
- `Plan`, `Reqs`, and `Reference` SHALL each be repeated once per link or reference.
- `Plan` SHALL NOT be skipped when the code completes a checked-off plan TODO, and SHALL end in `#L<line>`.
- `Reqs` SHALL NOT be skipped when the code implements a requirement, and SHALL carry the requirement ID, its one-line title, and a link to where it is defined.
- Prompts, model names, and token counts SHALL stay in the commit message (`commit-template.md`), not in source comments.
