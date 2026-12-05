**Task ID:** SA-139-PLUGIN-MANIFEST-FIELD-NOTE
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found another uncovered changelog item: Claude Code 2.1.326 (2026-11-16) — "Added a note in /plugin and claude plugin list when a malformed plugin.json field such as author or homepage is ignored" (Added section, verified verbatim in the official changelog). No existing REQ covers it: REQ-063 covers `plugin validate` (fail-fast validation) and the `/plugin` command surface, REQ-132/133 add validate warnings (TS hooks, bin/), REQ-135/136 add manifest/validate extensions — none covers load-time ignored-field diagnostics in `/plugin` / `plugin list`.
**Scope:** Add the new REQ-139-plugin-manifest-field-note.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-139-plugin-manifest-field-note.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-139-plugin-manifest-field-note.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted lines are reproduced verbatim in the REQ. Scope kept to what the source states: a note in `/plugin` and `claude plugin list` when a malformed manifest field is ignored. Classification of ignored vs. fatal fields, exact wording/placement of the note, caching semantics, whether `plugin list --json` gains a field, and whether `plugin validate` warning levels align are all open questions, not decided here. The REQ deliberately does not change `validate` fail-fast behavior, does not cover marketplace manifests (flagged as open question), and does not add behavior to install paths. Interim semantics (FR-139-06: ignored fields must not affect other fields' validity) is minimal and safe. Dependencies: REQ-063, REQ-132, REQ-133, REQ-135, REQ-138. Suggested milestone M2, to land with the plugin management surface (REQ-063 / SA-140 / SA-141 / SA-142 / SA-144 / SA-145 / SA-147).

---

## Reply（PM，2026-12-05）

已讀 REQ-139-plugin-manifest-field-note.md 全文（FR-139-01～06、NFR-139-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-148**（handoff 以「SA-139」為名，但 SA-139 已登錄 REQ-130（MCP task 背景化），避免重號故以 SA-148 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程建議已寫入 backlog：隨外掛管理面（REQ-063／REQ-131＝SA-140／REQ-132＝SA-141／REQ-133＝SA-142／REQ-135＝SA-144／REQ-136＝SA-145／REQ-138＝SA-147）同批實作。
- 範圍備註已記錄：僅涵蓋載入時忽略壞欄位＋提示此路徑；不改變 `plugin validate` fail-fast 行為；marketplace manifest 列開放問題；install 路徑不在本 REQ。
- 開放問題（malformed 判定、可忽略 vs 致命欄位切分、呈現形式、一次性 vs 常駐、marketplace 適用性、list --json 欄位、與 validate 錯誤分級對齊）維持 REQ 原文開放狀態，不自行決定。

PM 確認：REQ 已讀且已登錄 backlog。
