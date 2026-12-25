---
description: "Simulink Constant and Gain blocks SHALL be sized so their full value is visible, not Constant or -K-."
paths:
  - "**/*.slx"
  - "**/*.mdl"
---

# Simulink Constant and Gain Block Size

## Requirement

In every Simulink block diagram (`.slx`, `.mdl`, including subsystems, libraries, and models built or edited by script) that is created or modified, Constant and Gain blocks SHALL be resized so that their full value is visible in the block icon (for example `KP_SPEED` or `0.25`), not `Constant` or `-K-`.

## How

When building or editing a model through the MATLAB MCP server (`matlab/matlab-mcp.md`), set the block `Position` width from the length of its `Value` or `Gain` string, then confirm in the diagram that the value is shown in full.

## Rationale

A visible value lets a reviewer check the number without opening the block dialog.
