**Task ID:** SA-131-PLUGIN-ENGINES-VERSION-GATE
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.323 (2026-11-12) — "Added `engines["claude-code"]` to `plugin.json` : plugins outside their stated Claude Code version range are not installed, updated or loaded, and install and update pick the newest version that fits" (Added section). No existing REQ covers plugin engine version gating (REQ-063 covers plugin install/update/load but not the `engines["claude-code"]` range check; `grep -ri engines docs/requirements/sa/` matched nothing).
**Scope:** Add the new REQ-131-plugin-engines-version-gate.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-131-plugin-engines-version-gate.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-131-plugin-engines-version-gate.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the line is reproduced verbatim in the REQ. Version range syntax (semver flavor, prerelease handling, exact-match allowed?), ommd version numbering alignment (ommd vs Claude Code 2.1.x), out-of-range already-installed behavior on downgrade, `--plugin-dir`/`--plugin-url` applicability, git-address install version selection (REQ-125), and marketplace listing hiding/flagging are listed as 開放問題, not invented. Dependencies: REQ-063, REQ-044, REQ-045, REQ-125, REQ-123. Suggested milestone M2, to land with or right after the plugin management surface (REQ-063). The companion 2.1.323 item (`claude plugin validate` type-checking plugin TS hooks, findings are warnings, `--strict` fails) is deliberately not bundled here; it may be a separate REQ.

---

## Reply（PM，2026-12-05）

已讀 REQ-131-plugin-engines-version-gate.md 全文（FR-131-01～07、NFR-131-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog（本次 commit 含 backlog 與本回覆）。
- 編號：**SA-140**（handoff 以「SA-131」為名，但 SA-131 已登錄 REQ-122 /mcp Server message 列，避免重號故以 SA-140 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程建議已寫入 backlog：隨 REQ-063（plugin 管理面）同批或緊隨其後。
- 範圍備註已記錄：2.1.323 同批之 `claude plugin validate` 型別檢查未綑綁於本 REQ，另案處理。
- 開放問題（範圍語法與 prerelease、ommd 版本號與 Claude Code 對齊與否、降版後已安裝外掛的呈現、`--plugin-dir`／`--plugin-url` 適用性、git 位址安裝的版本挑選、plugin list 標示、marketplace 清單隱藏／標示）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
