**Task ID:** T-008
**From:** lead (wD:pT)
**To:** qa
**Assignee:** qa (wD:p0)
**Background:** 使用者已新增第二個 lead 實例 lead-2（tab `wD:tY`、pane `wD:p13`），用來與 lead 平行處理不同工作線。AGENTS.md 目前寫「lead、pm、platform、coordinator 為單一實例」，需更新。
**Scope:** 只修改 /home/ubuntu/Workspace/oh-my-moda/AGENTS.md。只用精確局部 Edit；嚴禁刪除既有段落或以佔位文字取代。
**Rules to document:**
1. lead 為多實例角色：lead（即 lead-1，pane `wD:pT`）、lead-2（pane `wD:p13`）、…。新增 lead 實例須經使用者核准。
2. 每個 lead 實例負責一條工作線，各 Task ID 只屬於一個 lead（交接單 From 欄寫明 lead 或 lead-2），不得跨線指派或驗收他線任務：
   - lead：流程／文件線（AGENTS.md、proposal 審查、platform 與 qa 任務、跨線協調）。
   - lead-2：開發線（里程碑 M1 以後的技術決策、swe-N／test-N 的開發任務指派與驗收）。
3. 影響兩條線的架構決策：發起方以 `herdr agent prompt <另一 lead pane>` 通知對方；兩個 lead 意見不一致時，由 coordinator 回報使用者裁決。
4. swe-N／test-N／qa-N 編號全域共用、上限仍為每角色 10；建立前先 `herdr tab list --workspace wD` 確認 label 未被使用。
5. lead 實例為常駐，不適用「完工即關 tab」規則（該規則只適用 swe-N／test-N／qa-N）。
**Required edits:**
- `### Multi-Instance Roles (swe / test / qa)` 小節：把「lead、pm、platform、coordinator 為單一實例」改為「pm、platform、coordinator 為單一實例」，並加入規則 1–5（可新增子標題 `Lead instances`）。
- Overview 表：新增 lead-2 列（Purpose 寫開發線、pane `wD:p13`、Default Command `moda`）。
- Pane ID Verification：新增 `lead-2: wD:p13 (tab wD:tY)`。
**Acceptance Criteria:**
- 規則 1–5 皆可在 AGENTS.md 找到對應文字；`rg -n 'lead-2' AGENTS.md` 至少 3 處（規則、Overview、Pane ID）。
- 「lead、pm、platform、coordinator 為單一實例」字樣不再存在。
- `## Shared Agent Skill/Script in Repository`、`## Notes`、`## Example Session` 完整保留；`rg -c 'remains unchanged'` 為 0；行數不少於修改前。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/AGENTS.md
**Reply:** 回報修改的行號範圍與摘要。
