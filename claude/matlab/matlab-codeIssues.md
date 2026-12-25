---
description: "MATLAB codeIssues SHALL be run on all code, and every warning and error SHALL be fixed or suppressed with a justification comment before committing."
paths:
  - "**/*.m"
  - "**/*.mlx"
---

# MATLAB Code Issues

## Requirement

`codeIssues` SHALL be run on every MATLAB file (`.m`, `.mlx`) that is created or modified, before it is committed.

Every warning and error it reports SHALL be either:

- **Mitigated:** the code is changed so the issue is no longer reported, or
- **Ignored with justification:** the issue is suppressed on that line with `%#ok<ID>`, and a comment on that line or the line above states why the code is correct as written.

A suppression without a justification comment SHALL NOT be committed. A file-wide or project-wide suppression (`%#ok` without an ID, or disabling a check in preferences) SHALL NOT be used.

## How

Through the MATLAB MCP server (`matlab/matlab-mcp.md`):

```matlab
issues = codeIssues(files);
disp(issues.Issues(:, {'Location', 'Severity', 'CheckID', 'Description'}));
```

Run it again after fixes. The file is ready to commit when the remaining issues are all justified suppressions.

Example of a justified suppression:

```matlab
% Grows by one per received frame; the count is not known in advance.
frames(end + 1) = frame; %#ok<AGROW>
```

## Rationale

Analyzer findings are cheap to fix when the code is fresh. A justified suppression records that someone looked and decided, so the next reviewer does not have to.
