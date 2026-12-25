---
description: "Simulink signal lines SHALL be routed with minimal crossings and SHALL NOT pass through blocks, with a line hop (bump) at unavoidable crossings."
paths:
  - "**/*.slx"
  - "**/*.mdl"
---

# Simulink Line Routing

## Requirement

In every Simulink block diagram (`.slx`, `.mdl`, including subsystems, libraries, and models built or edited by script) that is created or modified:

- Signal lines SHALL be routed to give the minimum number of line crossings.
- Lines SHALL NOT pass through blocks.
- Where a crossing cannot be avoided, the line crossing style SHALL be the line hop (bump), so a line visibly passes over the other instead of appearing to join it.

## How

When adding lines through the MATLAB MCP server (`matlab/matlab-mcp.md`), use `add_line(..., 'autorouting', 'smart')`, and reorder blocks or ports when routing alone cannot remove a crossing.

Turn on the bump in Simulink Preferences > Editor > Line crossing style > Line Hop.

## Rationale

Crossed lines hide which signal goes where and invite misreading in review.
