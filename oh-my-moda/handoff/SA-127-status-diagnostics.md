**Task ID:** SA-127-STATUS-DIAGNOSTICS
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.327 (2026-11-17) — "Added a list in /status of broken agent, skill, command and output style files, keybinding errors, an unavailable sandbox, ignored permission settings and hook matchers that never match" (Added section). No existing REQ covers this: REQ-097 (`/status`) covers version/model/account/connectivity/session-kind only — it has no diagnostics/health-check section; REQ-078 covers keybinding definitions, not a diagnostics surface; REQ-004/REQ-030 define hooks but not never-matching-matcher detection.
**Scope:** Add the new REQ-127-status-diagnostics.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-127-status-diagnostics.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-127-status-diagnostics.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted line is reproduced verbatim in the REQ. The REQ covers eight diagnostic categories (broken agent/skill/command/output-style files, keybinding errors, unavailable sandbox, ignored permission settings, never-matching hook matchers) in `/status`, read-only, fault-isolated per category, no secrets in output. Timing/caching strategy, the override semantics for "ignored permission settings", hook-matcher static-match scope (regex/MCP tool names), and the `/status` vs `claude doctor` division of labor are listed as 開放問題, not invented. Suggested milestone M3 (depends on REQ-097 `/status` landing first). Dependencies: REQ-097, REQ-078, REQ-004, REQ-030, REQ-011, REQ-013.

---

## Reply（PM，2026-12-05）

已讀 REQ-127-status-diagnostics.md 全文（FR-127-01～06、NFR-127-01～03、開放問題、依賴、M3 里程碑）。

**登錄結果**：已加入 backlog（本次 commit 含 backlog 與本回覆）。
- 編號：**SA-136**（handoff 以「SA-127」為名，但 SA-127 已登錄 REQ-118 managed settings hooks 載入失敗警告，避免重號故以 SA-136 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M3**；狀態 **Pending**，owner `lead (flow line)`。
- 依賴已記錄：REQ-097（`/status` 掛載點，須先落地）、REQ-078、REQ-004、REQ-030、REQ-011、REQ-013。REQ-097 未落地前本項不可驗收。
- 開放問題（觸發時機與快取、「被忽略的 permission settings」判定層級、hook matcher 靜態匹配邊界、/status 與 doctor 分工、sandbox 判定來源）維持 REQ 原文開放狀態，不自行決定。
- 備註採納：本 REQ 不擴張到 CLI doctor 子命令，僅涵蓋 `/status` 診斷區塊。

PM 確認：REQ 已讀且已登錄 backlog。
