---
description: "Simulink blocks and lines SHALL NOT overlap and SHALL be laid out left to right, inputs on the left, outputs and terminators on the right."
paths:
  - "**/*.slx"
  - "**/*.mdl"
---

# Simulink Block Layout

## Requirement

In every Simulink block diagram (`.slx`, `.mdl`, including subsystems, libraries, and models built or edited by script) that is created or modified:

- Blocks SHALL NOT overlap one another, including their names and port labels.
- Blocks and signal lines SHALL be spaced so that no line or block lies on top of another line or block.
- Blocks SHALL be laid out logically, with signal flow left to right: Inport and source blocks on the left, Outport, Terminator, and sink blocks (Scope, To Workspace, Display) on the right.

## How

When building or editing a model through the MATLAB MCP server (`matlab/matlab-mcp.md`), set each block's `Position` explicitly. `Simulink.BlockDiagram.arrangeSystem` may be used as a starting layout, then checked against this rule.

## Rationale

Left-to-right flow with no overlap lets a reviewer read the diagram in one pass.
