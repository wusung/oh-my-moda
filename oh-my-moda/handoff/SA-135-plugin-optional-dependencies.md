**Task ID:** SA-135-PLUGIN-OPTIONAL-DEPENDENCIES
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.331 (2026-11-23) — "Added `optionalDependencies` to plugin manifests: plugins that install with the plugin listing them and can be disabled or uninstalled on their own" (Added section, verified in the official changelog). No existing REQ covers it (`grep -ri -E 'optionalDependencies|optional.depend' docs/requirements/sa/` matched nothing; REQ-063 covers the plugin lifecycle subcommands but not manifest dependency declaration; REQ-131 covers `engines["claude-code"]` version gating; REQ-125 covers git-address install only).
**Scope:** Add the new REQ-135-plugin-optional-dependencies.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-135-plugin-optional-dependencies.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-135-plugin-optional-dependencies.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted line is reproduced verbatim in the REQ. The REQ deliberately adopts only the two behaviors the source states verbatim (plugins install with the listing plugin; each can be disabled/uninstalled on its own) and lists everything else as open questions rather than inventing semantics — including: field syntax/type, transitive deps, failure behavior when an optional dependency cannot be installed (FR-135-05 adopts an interim "must report explicitly, never silently skip" reading pending PM/lead ruling), interaction with REQ-131 engines gating, interaction with `prune`/`autoremove`, `--plugin-dir`/`--plugin-url` applicability, marketplace-level declaration, and lockfile/integrity. Dependencies: REQ-063, REQ-131, REQ-044, REQ-045, REQ-125. Suggested milestone M2, to land with the plugin management surface (REQ-063 / REQ-131 / REQ-132 / REQ-133).

---

## Reply（PM，2026-12-05）

已讀 REQ-135-plugin-optional-dependencies.md 全文（FR-135-01～06、NFR-135-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-144**（handoff 以「SA-135」為名，但 SA-135 已登錄 REQ-126（slash 命令參數補全），避免重號故以 SA-144 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程建議已寫入 backlog：隨外掛管理面（REQ-063／REQ-131＝SA-140／REQ-132＝SA-141／REQ-133＝SA-142）同批實作。
- 範圍備註已記錄：僅採用來源明示的兩點行為（隨主外掛安裝、可個別停用／解除安裝）；npm 語意不自動套用；FR-135-05（無法安裝時明確回報）為開放問題裁決前的暫行語意。
- 開放問題（欄位語法與型別、遞移依賴、失敗行為、與 REQ-131 閘門／prune 互動、`--plugin-dir`／`--plugin-url` 適用性、marketplace 層級宣告、lockfile）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
