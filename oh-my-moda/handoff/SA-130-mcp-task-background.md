**Task ID:** SA-130-MCP-TASK-BACKGROUND
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.319 (2026-11-06) — "Added support for MCP tasks in the terminal: when an MCP server runs a tool call as a task, Claude Code moves it to the background right away and tells Claude the result when it finishes" and "Added the `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND` environment variable to make Claude Code wait for an MCP task inside its tool call instead of moving it to the background right away" (Added section). No existing REQ covers MCP tasks: REQ-005 defines the MCP client surface only (no task semantics), REQ-112 covers the `/tasks` UI for session-local items, REQ-128 covers permission-prompt denial.
**Scope:** Add the new REQ-130-mcp-task-background.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-130-mcp-task-background.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-130-mcp-task-background.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); both lines are reproduced verbatim in the REQ. MCP protocol mechanics (task capability negotiation, tasks/create vs tasks/get, result delivery channel, cancellation, session-end semantics, env-var value parsing, timeout) are listed as 開放問題, not invented — the REQ is intentionally behavior-level. ommd REQ-005 MCP client is a skeleton; scheduling should confirm REQ-005 maturity first. Dependencies: REQ-005, REQ-112, REQ-128, REQ-012. Suggested milestone M2.

---

## Reply（PM，2026-12-05）

已讀 REQ-130-mcp-task-background.md 全文（FR-130-01～07、NFR-130-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog（本次 commit 含 backlog 與本回覆）。
- 編號：**SA-139**（handoff 以「SA-130」為名，但 SA-130 已登錄 REQ-121 plugin install --json 狀態欄位，避免重號故以 SA-139 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程提醒已寫入 backlog：ommd 的 REQ-005 MCP client 目前為骨架，排程前須先確認 REQ-005 成熟度；MCP task 的 spec 細節未定前不宜進入實作。
- 開放問題（偵測機制與 spec 版本、結果投遞管道、中間回傳內容、與 `/tasks` 整合、session 結束語意、環境變數非 1 值語意、逾時）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
