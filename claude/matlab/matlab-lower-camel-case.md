---
description: "MATLAB function and variable names SHALL use lowerCamelCase."
paths:
  - "**/*.m"
  - "**/*.mlx"
---

# MATLAB Lower Camel Case

## Requirement

Every MATLAB function name and variable name SHALL use lowerCamelCase: the first word all lowercase, each following word capitalized, no underscores.

| Correct | Incorrect |
| --- | --- |
| `sampleTime` | `sample_time`, `SampleTime`, `sampletime` |
| `buildTarget` | `build_target`, `BuildTarget` |
| `canFrameCount` | `CAN_frame_count` |

This covers functions (main, local, nested, and methods), variables, function arguments, and struct fields Claude creates. An acronym is treated as a word: `xcpPort`, not `XCPPort`.

### Exceptions

- **Classes** (`classdef`) follow MATLAB convention: UpperCamelCase.
- **Constants** may use `UPPER_SNAKE_CASE`.
- **Names fixed by an outside interface**: Simulink block parameters, S-function/TLC callbacks (`mdlOutputs`), System object methods (`stepImpl`), generated code symbols, file formats, and third-party APIs keep the name that interface requires.
- **Loop indices** `i`, `j`, `k` and single-letter math names are allowed.

A function's file name SHALL match its function name, so files follow the same rule.

## Rationale

One naming style makes code easier to read and search, and matches MATLAB's own function-naming convention.
