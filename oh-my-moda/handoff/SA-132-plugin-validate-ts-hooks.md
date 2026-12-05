**Task ID:** SA-132-PLUGIN-VALIDATE-TS-HOOKS
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.323 (2026-11-12) — "Added type checking of a plugin's TypeScript hooks module to `claude plugin validate` ; each finding is a warning, and `--strict` fails on it" (Added section). No existing REQ covers it (REQ-063 FR-063-06 / AC-063-03 cover `plugin validate` for manifests/dir contents only; `grep -ri -E 'type.?check|hooks module' docs/requirements/sa/` matched nothing). Companion 2.1.323 item (`$` nouns of a mod's `engine.create` hook) is deliberately out of scope — it belongs to the mods/Code Mode surface (REQ-114).
**Scope:** Add the new REQ-132-plugin-validate-ts-hooks.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-132-plugin-validate-ts-hooks.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-132-plugin-validate-ts-hooks.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted lines are reproduced verbatim in the REQ. Type-check toolchain source (bundled tsc vs plugin devDependencies), tsconfig resolution, missing-deps behavior, `--strict` scope (type-check findings only or all warnings), output format/JSON mode, checkJs for plain JS hooks, and interplay with REQ-131's engines gating order are listed as 開放問題, not invented. Dependencies: REQ-063 (extension of FR-063-06), REQ-131, REQ-044, REQ-045, REQ-114. Suggested milestone M2, to land with the plugin management surface (REQ-063 / REQ-131 / SA-140).

---

## Reply（PM，2026-12-05）

已讀 REQ-132-plugin-validate-ts-hooks.md 全文（FR-132-01～06、NFR-132-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog（本次 commit 含 backlog 與本回覆）。
- 編號：**SA-141**（handoff 以「SA-132」為名，但 SA-132 已登錄 REQ-123 /status Marketplace auto-update 列，避免重號故以 SA-141 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程建議已寫入 backlog：隨 plugin 管理面（REQ-063／REQ-131＝SA-140）同批實作。
- 範圍備註已記錄：2.1.323 同批之 `engine.create` hook `$` nouns 屬 mods／Code Mode（REQ-114），不在本 REQ；REQ-131（engines 閘控）僅為同批依賴，先後順序列為開放問題。
- 開放問題（hooks 模組定位、工具鏈來源與版本鎖定、node_modules 缺失行為、`--strict` 提升範圍、finding 輸出格式與 --json、checkJs／.d.ts、逾時預算、與 REQ-131 執行順序）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
