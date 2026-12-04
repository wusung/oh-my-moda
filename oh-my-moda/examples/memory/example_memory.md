---
name: sa-045-example-memory
description: Example of an auto-captured memory entry from an agent run
metadata:
  node_type: memory
  type: project
---

## Key Decisions

- Plugin loading reused the already-merged `--plugin-dir` implementation instead of duplicating logic for `--plugin-url` downloads
- Zip archives are extracted to a cache directory before loading; path traversal entries are rejected

**Why:** Captured from the agent run; the decision above was made during this execution.

**How to apply:** Use these decisions as project context for follow-up work; verify against the current codebase before relying on them.
