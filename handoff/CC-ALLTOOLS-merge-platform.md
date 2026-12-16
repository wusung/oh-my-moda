**Task ID:** CC-ALLTOOLS
**PR:** #191 https://github.com/wusung/oh-my-moda/pull/191
**分支：** CC-ALLTOOLS-swe-20261451
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-swe-20261451
**Head：** 9c59977491f64431683be017875d7c51b0eeb162
**標題：** Redo --tools unknown-tool fail-closed lists valid names
**開立：** task_pr.py 2026-12-16 11:43:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: CC-ALLTOOLS
Branch: CC-ALLTOOLS-swe-20261451
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-swe-20261451
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/CC-ALLTOOLS-swe-20261451.md
Commits (main..HEAD):
9c599774 CC-ALLTOOLS: Redo --tools unknown-tool fail-closed lists valid names

Files changed:
- crates/oh-my-moda-cli/src/tools.rs: parse_tools moved here with built-in tool name allowlist + fail-closed validation listing valid names (REQ-250 AC-250-R04)
- crates/oh-my-moda-cli/src/tools/tests.rs: new, 6 unit tests for parse_tools (all passing)
- crates/oh-my-moda-cli/src/args.rs: parse_tools delegates to crate::tools::parse_tools (one-line delegation; local definition removed)
- docs/notes/swe/CC-ALLTOOLS.md: new redo note (result / root cause / lesson)

Acceptance conditions addressed (docs/acceptance/CC-ALLTOOLS.md):
- #2 ❌ --tools "bogus": now exits 2 with stderr listing valid tool names (Read/Write/Edit/Bash/Glob/Grep/WebFetch/...). Fixed.
- #1 ✅ --tools "": unchanged, still exit 2 "requires at least one tool name".
- #3-7 ⏭: remain document/REQ layer checks (REQ-016 dependency), unchanged by this redo.

Fix against return cause: unknown tool name fail-closed at CLI parse, listing valid names.

**已合入：** PR #191 4a76104b9e0fd180980f9b5c201b18338b2d357a（pr_merge.py）
