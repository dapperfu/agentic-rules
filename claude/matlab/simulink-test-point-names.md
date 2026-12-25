---
description: "Every Simulink test point signal SHALL have its signal name displayed."
paths:
  - "**/*.slx"
  - "**/*.mdl"
---

# Simulink Test Point Signal Names

## Requirement

In every Simulink block diagram (`.slx`, `.mdl`, including subsystems, libraries, and models built or edited by script) that is created or modified, every signal marked as a test point SHALL be named, and that name SHALL be displayed on the line.

## How

Through the MATLAB MCP server (`matlab/matlab-mcp.md`), give the source port a name and mark it as a test point. A named line shows its label in the diagram; do not hide it.

```matlab
ph = get_param(blk, 'PortHandles');
set_param(ph.Outport(1), 'Name', 'speed_err', 'TestPoint', 'on');
```

## Rationale

A test point is a signal someone will watch, log, or measure over XCP. Its name on the diagram ties the line to that measurement.
