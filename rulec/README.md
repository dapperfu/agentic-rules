# rulec

Bi-directional converter and validator for Claude Code (`.claude/rules/*.md`) and Cursor (`.cursor/rules/*.mdc`) rule files.

```
cargo build --release
rulec convert --to claude ../cursor_rules -o out/       # whole tree, keeps the directory layout
rulec convert --to cursor a.md b.md --stdout            # individual files
rulec validate ../claude_rules ../cursor_rules --strict
```

| Cursor                               | Claude                                   |
|--------------------------------------|------------------------------------------|
| `alwaysApply: true`                  | no `paths` (loaded at launch)            |
| `globs: [...]`, `alwaysApply: false` | `paths:` YAML list                       |
| description only (Agent Requested)   | always-loaded + warning (no equivalent)  |
| nothing set (Manual)                 | always-loaded + warning (no equivalent)  |

`description` is kept in both directions. Unknown keys are carried over, with a warning.
The body is rewritten as follows: `x.md`↔`x.mdc` refs in backticks, only for rule files in the batch; `.claude/rules`↔`.cursor/rules`.
IDE/app and model references are separate. IDE/app references are always swapped (`Claude Code`/`Claude` ↔ `Cursor IDE`/`Cursor`, `{{claude_version}}` ↔ `{{cursor_version}}`). Model references (`Claude Sonnet 4`, `claude-opus-5-5`) are never touched, and neither are phrases naming both agents ("Claude and Cursor"). See `src/agent.rs`.
