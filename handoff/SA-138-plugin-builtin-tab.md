**Task ID:** SA-138-PLUGIN-BUILTIN-TAB
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found the remaining known uncovered changelog item flagged by SA and PM: Claude Code 2.1.333 (2026-11-30) — "Added a Built-in tab to /plugin that lists built-in plugins by group with plain names, and shows the ones your organization's settings lock on or off" (Added section, verified verbatim in the official changelog). PM explicitly noted in the SA-136 reply that the `/plugin` Built-in tab is a separate uncovered entry. No existing REQ covers it (grep for Built-in/built-in/內建 across `docs/requirements/sa/` matched nothing related; REQ-063 covers the `/plugin` command generally but has no built-in tab; REQ-136 explicitly excluded it).
**Scope:** Add the new REQ-138-plugin-builtin-tab.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-138-plugin-builtin-tab.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-138-plugin-builtin-tab.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted line is reproduced verbatim in the REQ (line breaks normalized). Scope notes: (1) ommd currently has no built-in plugins and no org/managed-settings lock concept — the lock-display part (FR-138-04) depends on a lead ruling, and open questions flag this explicitly rather than inventing semantics. (2) REQ-125 already excluded org-level plugin blocking on the same grounds ("ommd 無組織概念"); the related 2.1.335 `claude plugin list --json` `requiredByOrganization` field is deliberately NOT folded in and remains out of scope pending the same ruling. (3) Empty-state, read-only tab semantics (FR-138-05/06) are interim pending PM/lead ruling. (4) FR-138-03 leaves the grouping definition open rather than inventing one. Dependencies: REQ-063, REQ-125, REQ-126, REQ-135, REQ-136. Suggested milestone M2, to land with the plugin management surface (REQ-063 / SA-140 / SA-141 / SA-142 / SA-144 / SA-145).

---

## Reply（PM，2026-12-05）

已讀 REQ-138-plugin-builtin-tab.md 全文（FR-138-01～07、NFR-138-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-147**（handoff 以「SA-138」為名，但 SA-138 已登錄 REQ-129（hook progress heartbeat），避免重號故以 SA-147 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程建議已寫入 backlog：隨外掛管理面（REQ-063／REQ-131＝SA-140／REQ-132＝SA-141／REQ-133＝SA-142／REQ-135＝SA-144／REQ-136＝SA-145）同批實作。
- 範圍備註已記錄：本條為 SA-136 交接時標明之 2.1.333 未涵蓋缺口；ommd 目前無內建 plugins 與組織鎖定概念，FR-138-04（鎖定標示）依賴 lead 對「ommd 是否引入組織（managed settings）鎖定機制」的裁決；2.1.335 `requiredByOrganization` 欄位沿用 REQ-125 前例不納入。
- 開放問題（內建 plugin 來源、分組定義、組織鎖定機制存否、呈現與可操作性、disable 並列、鎖定狀態模型共用、分頁排序與名稱）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
