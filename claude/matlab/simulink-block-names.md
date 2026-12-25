---
description: "Every Simulink block SHALL have its block name displayed."
paths:
  - "**/*.slx"
  - "**/*.mdl"
---

# Simulink Block Names

## Requirement

In every Simulink block diagram (`.slx`, `.mdl`, including subsystems, libraries, and models built or edited by script) that is created or modified, every block SHALL have its block name displayed.

## How

Through the MATLAB MCP server (`matlab/matlab-mcp.md`):

```matlab
blocks = find_system(mdl, 'LookUnderMasks', 'all', 'Type', 'Block');
set_param(blocks, 'ShowName', 'on');   % apply per block if a vector set fails
```

## Rationale

A visible name says what each block is for without selecting it.
