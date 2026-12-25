---
description: "Every MATLAB document saved SHALL be smart indented by MATLAB first."
paths:
  - "**/*.m"
  - "**/*.mlx"
---

# MATLAB Automatic Indentation

## Requirement

Every MATLAB document (`.m` and `.mlx`) that is created or modified SHALL be automatically indented with MATLAB's own smart indent before it is saved.

Indentation SHALL come from MATLAB, not from hand spacing, another formatter, or a text editor. Per `matlab/matlab-mcp.md`, this SHALL be done through the MATLAB MCP server.

## How

Open the file in the MATLAB Editor API, smart indent it, and save it:

```matlab
doc = matlab.desktop.editor.openDocument(fullfile(pwd, 'src', 'saturate_torque.m'));
doc.smartIndentContents();
doc.save();
doc.close();
```

The indent width and style are MATLAB's Editor preferences. They SHALL NOT be changed to suit a single file.

## Commits

- The indented file is the file that is committed. An unindented MATLAB file SHALL NOT be committed.
- Indenting an existing file that was not otherwise changed SHALL be its own commit, so whitespace changes do not hide logic changes in review.

## Scope

This rule covers MATLAB code files. Code generated from Simulink models is not covered and SHALL NOT be re-indented by hand.

## Rationale

One indenter, MATLAB's, gives every file the same layout, so diffs show real changes rather than spacing.
