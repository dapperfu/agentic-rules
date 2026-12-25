---
description: "Every Simulink subsystem SHALL be zoomed to fit the window (Spacebar) before the model is saved."
paths:
  - "**/*.slx"
  - "**/*.mdl"
---

# Simulink Zoom to Fit

## Requirement

Before a Simulink model or library (`.slx`, `.mdl`) that was created or modified is saved, the top level and every subsystem in it SHALL be zoomed to fit the window, the same as pressing Spacebar in the Simulink Editor.

## How

Through the MATLAB MCP server (`matlab/matlab-mcp.md`), open each system and fit it to view before saving:

```matlab
systems = [{mdl}; find_system(mdl, 'LookUnderMasks', 'all', 'BlockType', 'SubSystem')];
for k = 1:numel(systems)
    open_system(systems{k});
    set_param(systems{k}, 'ZoomFactor', 'FitSystem');
end
save_system(mdl);
```

## Rationale

The saved zoom is what the next person sees when they open the subsystem. Fit to view shows the whole diagram at once, with nothing off screen.
