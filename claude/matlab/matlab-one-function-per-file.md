---
description: "Each MATLAB .m file SHALL hold one public function named after the file; grab-bag utility files SHALL NOT be used."
paths:
  - "**/*.m"
---

# MATLAB One Function Per File

## Requirement

Each `.m` function file SHALL contain one public function, and the file SHALL be named after it (`buildTarget.m` holds `buildTarget`).

Local functions are allowed only as private helpers of that main function. They SHALL NOT be a way to bundle unrelated utilities.

A grab-bag file (`utils.m`, `helpers.m`, `common.m`) that dispatches to or returns a dozen unrelated utilities SHALL NOT be written. Each utility SHALL be its own file, named for what it does.

To group related functions, use a folder, a package folder (`+name/`), or a `private/` folder, not one large file.

### Exceptions

- **Class files** (`classdef`) hold their methods.
- **Test files** (`matlab.unittest` function-based tests) hold their test functions.
- **Simulink callbacks or S-function files** whose structure is fixed by the interface.

## Rationale

A 1:1 mapping between function and file makes code findable by name, keeps `which` and the path unambiguous, gives clean per-function git history, and keeps files small.
