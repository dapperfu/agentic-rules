---
description: "All interaction with MATLAB and Simulink goes through the MATLAB MCP server."
paths:
  - "**/*.m"
  - "**/*.mlx"
  - "**/*.slx"
  - "**/*.mdl"
  - "**/*.sldd"
  - "**/*.mat"
  - "**/*.prj"
---

# MATLAB MCP Integration

## Requirement

All interactions with MATLAB SHALL go through the MATLAB MCP (Model Context Protocol) server.

This covers running MATLAB code and scripts, opening, editing, simulating, and building Simulink models, generating code, running tests, and reading the workspace or data dictionaries.

MATLAB SHALL NOT be launched or driven any other way, including `matlab -batch`, `matlab -r`, the MATLAB Engine API, or a shell, for these interactions.

## When the MCP is unavailable

When the MATLAB MCP server is not configured or does not respond, SHALL stop and tell the user. SHALL NOT fall back to calling MATLAB directly.

## Rationale

One path into MATLAB keeps every action visible, reviewable, and repeatable, and avoids a second MATLAB session changing model or workspace state out of sight.
