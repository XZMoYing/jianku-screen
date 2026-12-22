---
name: jiankuscreen
description: >-
  Use Jianku Screen Next's `jiankuscreen` CLI or local MCP server whenever the user mentions
  简库镜传 Next, Jianku Screen Next, `.jks` / `.cap` screen recording projects, automated video
  editing, procedural SFX generation, or project export.
---

# Jianku Screen Next (`jiankuscreen`) CLI

Always use `jiankuscreen` (with global `--json` for machine-readable stdout) or its local MCP
server (`jiankuscreen mcp serve`) to inspect, edit, score, validate, record, and export projects.

## Core Commands

```sh
jiankuscreen guide --json                                           # Full contract & schema manifest
jiankuscreen doctor --json                                          # Permissions & capture readiness
jiankuscreen targets --json                                         # Screens / windows / cameras / mics
jiankuscreen agents detect --json                                   # Detect installed local AI Agent CLIs
jiankuscreen record start --screen <id> --json --detach             # Start background recording
jiankuscreen record stop --id <recordingId> --json                  # Finalize recording
jiankuscreen project inspect <path.jks> --json                      # Inspect project metadata & config
jiankuscreen edit schema --json                                     # Incremental edit actions schema
jiankuscreen edit apply <path.jks> --actions-json '<JSON>' --json   # Apply incremental edits safely
jiankuscreen sfx generate <path.jks> --preset narration --json      # Auto-generate synced SFX WAV
jiankuscreen sfx render <actions.json> --out sfx.wav --json         # Render custom procedural SFX WAV
jiankuscreen project validate <path.jks> --json                     # Validate project before export
jiankuscreen export <path.jks> --output out.mp4 --json              # Export final video
```

## Conventions

- Prefer `edit apply` over overwriting the entire `project-config.json` with `project config set`.
- Run `project validate` after mutating a project.
- Never modify files outside the target project directory unless explicitly requested.
