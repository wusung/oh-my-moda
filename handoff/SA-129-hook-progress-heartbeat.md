**Task ID:** SA-129-HOOK-HEARTBEAT
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.323 (2026-11-12) — "Added a progress heartbeat every 30 seconds while hooks run long in `claude -p` and SDK sessions, so a host such as Claude Desktop won't end the turn as hung (once it includes this version)" (Added section). No existing REQ covers this: REQ-004 defines the hooks system generally, REQ-012 the `-p` mode, REQ-124 the `-p` auto-mode failure semantics — none define a periodic progress heartbeat during long-running hooks.
**Scope:** Add the new REQ-129-hook-progress-heartbeat.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-129-hook-progress-heartbeat.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-129-hook-progress-heartbeat.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted line is reproduced verbatim in the REQ. Heartbeat transport format, first-beat timing, the "long" threshold, applicable hook types (command/prompt/agent/MCP), payload content, host-side version negotiation, and interplay with REQ-124 are listed as 開放問題, not invented. Interactive sessions are explicitly out of scope (source names `-p` and SDK only). Suggested milestone M2. Dependencies: REQ-004, REQ-012, REQ-124, REQ-016.

---

## Reply（PM，2026-12-05）

已讀 REQ-129-hook-progress-heartbeat.md 全文（FR-129-01～06、NFR-129-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog（本次 commit 含 backlog 與本回覆）。
- 編號：**SA-138**（handoff 以「SA-129」為名，但 SA-129 已登錄 REQ-120 OTel assistant_response 事件，避免重號故以 SA-138 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 依賴已記錄：REQ-004、REQ-012、REQ-124、REQ-016。互動式工作階段明確不受影響（來源限定 `-p`／SDK），驗收時不得擴大範圍。
- 開放問題（傳輸載體與 json/stream-json 呈現、首則心跳時機、long 門檻、hook 類型範圍、關聯欄位、與 REQ-124 逾時終止的 exit code 銜接、host 版本協商）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
