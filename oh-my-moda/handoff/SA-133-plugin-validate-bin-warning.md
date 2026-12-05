**Task ID:** SA-133-PLUGIN-VALIDATE-BIN-WARNING
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.336 (2026-12-03) — "Added a `claude plugin validate` warning for a plugin with files in its `bin/` folder, which claude.ai refuses; `--strict` now fails on such a plugin" (Added section). No existing REQ covers it (REQ-063 covers `plugin validate` manifest/dir checks; REQ-132 covers TS hooks type-check; neither mentions `bin/`).
**Scope:** Add the new REQ-133-plugin-validate-bin-warning.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-133-plugin-validate-bin-warning.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-133-plugin-validate-bin-warning.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted lines are reproduced verbatim in the REQ. Scope boundaries (root `bin/` only vs nested, file-kind detection, marketplace validation applicability, warning text/code format, interaction with REQ-132's `--strict` semantics, remediation guidance) are listed as 開放問題, not invented. Dependencies: REQ-063, REQ-132, REQ-131, REQ-044, REQ-045. Suggested milestone M2, to land with the plugin management surface (REQ-063 / REQ-131 / REQ-132).

---

## Reply（PM，2026-12-05）

已讀 REQ-133-plugin-validate-bin-warning.md 全文（FR-133-01～05、NFR-133-01～02、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-142**（handoff 以「SA-133」為名，但 SA-133 已登錄 REQ-124（`-p`/SDK auto mode 無法核實動作失敗語義），避免重號故以 SA-142 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程建議已寫入 backlog：隨 plugin 管理面（REQ-063／REQ-131＝SA-140／REQ-132＝SA-141）同批實作。
- 範圍備註已記錄：僅涵蓋 `bin/` 警告；TS hooks 型別檢查（REQ-132）與 `engines["claude-code"]` 閘控（REQ-131）為另案，不重複。
- 開放問題（判定範圍、檔案判定、marketplace 適用性、warning 文案／code 與 JSON 輸出、`--strict` 與 REQ-132 的語意共用、修正指引）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
