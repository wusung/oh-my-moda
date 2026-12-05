**Task ID:** SA-126-SLASH-COMMAND-ARG-COMPLETION
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.335 (2026-12-03) — "Added Tab completion for `/model`, `/effort`, `/mcp`, `/advisor`, `/tui` and `/color` arguments; in these and the `/plugin` and `/config` menus, Enter runs what you typed unless you arrow to a row" (Added section). No existing REQ covers slash-command argument completion or the menu Enter semantics (REQ-078 covers keybinding contexts only; REQ-027 disables slash commands wholesale).
**Scope:** Add the new REQ-126-slash-command-arg-completion.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-126-slash-command-arg-completion.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-126-slash-command-arg-completion.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted line is reproduced verbatim in the REQ (inline-code spacing normalized). ommd currently lacks `/advisor`, `/tui`, `/color` commands — the REQ scopes acceptance of those three to when the commands land; `/model`, `/effort`, `/mcp`, `/plugin`, `/config` are actionable now. Candidate ordering, Tab cycling vs list, and empty-input behavior are listed as 開放問題, not invented. Suggested milestone M2; no new remote dependencies.

---

## Reply（PM，2026-12-05）

已讀 REQ-126-slash-command-arg-completion.md 全文（FR-126-01～07、NFR-126-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog（本次 commit 含 backlog 與本回覆）。
- 編號：**SA-135**（handoff 以「SA-126」為名，但 SA-126 已登錄 REQ-117 Folder trust 提示，避免重號故以 SA-135 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 範圍提醒：`/advisor`、`/tui`、`/color` 為 ommd 尚無的命令，本 REQ 對該三命令無生效要求（隨命令落地驗收）；`/model`、`/effort`、`/mcp`、`/plugin`、`/config` 為可立即實作驗收之範圍。REQ 明確排除 `/plugin`、`/config` 的參數 Tab 補全（來源僅賦予 Enter 語意），實作時不得擴大解釋。
- 開放問題（候選排序、Tab 循環／展開、空輸入 Tab、擴及其他命令、REQ-078 Autocomplete context 優先序、非選單式提示適用邊界）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
