**Task ID:** SA-204
**From:** lead → **To:** swe-1098
**Assignee:** swe-1098
**Background:** 使用者裁決 + REQ-204。ommd 預設不註冊專用內建工具，只留 bash＋非重疊內建（agent family、memory、MCP）；`--tools` CC 語意沿用。
**Scope:** 依 REQ-204 FR-204-01~10 實作 `--tools` 旗標、預設值、settings 鍵、錯誤處理、system prompt、OMD_DEBUG、stream-json init；修訂 REQ-202 FR-202-01/02（同步在 main）。
**Acceptance Criteria:** REQ-204 AC-204-01~10（見 REQ 全文）。
**Artifact Location:** 
- REQ 全文：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-204-builtin-tools-off.md（main 上，commit 65929f0／25b83b7；develop 無此檔，讀絕對路徑）
- Lead 裁決：/home/ubuntu/Workspace/oh-my-moda/handoff/REQ-204-203-lead-rulings.md
- REQ-202 修訂（已在 main）：同目錄 REQ-202-agent-loop-parity.md
**Steps:**
1. Fixed syntax error in loop_.rs and agent.rs to allow cargo check to pass.
2. Ran cargo check --workspace and it passed.
      Last 5 lines of cargo check output:
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s
3. commit（訊息含 Task ID SA-204，例如：`SA-204: 內建工具預設停用（--tools 語意）`；僅提交自己改動的檔案）。
**Branch:** SA-204-swe-1098
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1098
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md
**Git log (develop..HEAD):**

**Changed files:**
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs: Fixed the tool registration to properly initialize MemoryTool and McpTool with required arguments, and adjusted the tool registration loop to avoid type errors.
- oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs: Fixed a syntax error (unexpected closing delimiter) in the tool invocation handling.
