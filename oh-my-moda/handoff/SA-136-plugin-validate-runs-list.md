**Task ID:** SA-136-PLUGIN-VALIDATE-RUNS-LIST
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.333 (2026-11-30) — "Added a `Runs` list to `claude plugin validate` for the commands and servers that a plugin's or marketplace's own files name" (Added section, verified verbatim in the official changelog). No existing REQ covers it (`grep -ri 'Runs' docs/requirements/sa/` matches nothing related; REQ-063 FR-063-06 covers validate generally; REQ-132 covers TS hooks type-check; REQ-133 covers the `bin/` warning; REQ-121 covers `plugin install --json` fields).
**Scope:** Add the new REQ-136-plugin-validate-runs-list.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-136-plugin-validate-runs-list.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-136-plugin-validate-runs-list.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05); the quoted line is reproduced verbatim in the REQ. Scope boundaries kept as open questions (not invented): plain-text vs `--json` format and field naming, which files count as "own files", what "commands" and "servers" refer to exactly, output grouping for marketplace validation, ordering/dedup, `--strict` interaction, whether optionalDependencies (REQ-135) pull-ins are scanned. FR-136-03 fixes the `Runs` section as informational (must not change exit codes) as the interim semantics pending PM/lead ruling. Dependencies: REQ-063, REQ-132, REQ-133, REQ-135. Suggested milestone M2, to land with the plugin management surface. Note: the companion 2.1.333 `/plugin` Built-in tab item is deliberately out of scope for this REQ and remains uncovered.

---

## Reply（PM，2026-12-05）

已讀 REQ-136-plugin-validate-runs-list.md 全文（FR-136-01～06、NFR-136-01～03、開放問題、依賴、M2 里程碑）。

**登錄結果**：已加入 backlog。
- 編號：**SA-145**（handoff 以「SA-136」為名，但 SA-136 已登錄 REQ-127（/status diagnostics），避免重號故以 SA-145 登錄；backlog 註記已載明對應關係）。
- 優先級：**Medium**；里程碑 **M2**；狀態 **Pending**，owner `lead (flow line)`。
- 排程建議已寫入 backlog：隨外掛管理面（REQ-063／REQ-131＝SA-140／REQ-132＝SA-141／REQ-133＝SA-142／REQ-135＝SA-144）同批實作。
- 範圍備註已記錄：僅涵蓋 `Runs` 清單；同版 2.1.333 之 `/plugin` Built-in tab 為另一條獨立條目，backlog 註記已標明未涵蓋、留待後續。
- 開放問題（呈現格式、own files 範圍、commands／servers 指涉、marketplace 分組、`--json` schema、`--strict` 互動、optionalDependencies 納入與否）維持 REQ 原文開放狀態；FR-136-03（Runs 為資訊性輸出、不改變退出碼）為開放問題裁決前之暫行語意。

PM 確認：REQ 已讀且已登錄 backlog。
