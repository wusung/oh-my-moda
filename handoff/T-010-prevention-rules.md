**Task ID:** T-010
**From:** lead (wD:pT)
**To:** qa
**Assignee:** qa-1 (wD:p0)
**Background:** 2026-12-02 lead-2 在 T-007 中斷 swe-2 後自行修改 loop_.rs／moda.rs（越權），且從未 Read AGENTS.md，不知道 lead 只負責決策／指派／驗收。需補上預防規則。
**Scope:** 只修改 /home/ubuntu/Workspace/oh-my-moda/AGENTS.md。只用精確局部 Edit；嚴禁刪除既有段落或以佔位文字取代。備份已在 handoff/backup/T-010/AGENTS.md.bak（257 行）。
**Rules to document（新增小節 `### 8. Rule Acknowledgement & No-Takeover`，放在 `### 7. Stuck Agent Detection & Recovery` 之後、`---` 之前）:**
1. 每個角色收到交接單時，第一步必須 Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，並在 Received 回覆中附上 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 的 hash 與 `wc -l AGENTS.md` 行數；未附者視為未讀規範，指派者應退回。
2. AGENTS.md 有變更並 commit 後，coordinator 以 `herdr agent prompt <pane> "AGENTS.md 已更新至 <hash>，請重新 Read 後回覆 hash"` 廣播給所有常駐角色（lead、lead-2、pm、platform）及執行中的 swe-N／test-N／qa-N。
3. lead 實例中斷 swe-N／test-N／qa-N 後，不得自行接手修改檔案；必須：(a) 保存半成品 diff 至 `handoff/backup/<TaskID>/`；(b) 關閉該 tab 或退回；(c) 指派新實例（附原 Task ID）。lead 自行編輯程式碼或交付物一律視為 §7 的「越權」訊號。
4. 違規處置：coordinator 偵測到 lead 越權時，送 esc 中斷、保存 diff、回報使用者，由使用者決定還原或保留。
**Acceptance Criteria:**
- 規則 1–4 皆可在新小節找到對應文字，指令可直接複製執行。
- `## Shared Agent Skill/Script in Repository`、`## Notes`、`## Example Session` 完整保留；`rg -c 'remains unchanged' AGENTS.md` 仍為 1（§7 範例那一處）；行數 > 257。
- 完成後 `git add AGENTS.md && git commit -m "docs(agents): T-010 rule acknowledgement and no-takeover"`（不得用 -c user.name/-c user.email）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/AGENTS.md
**Reply:** 回報新小節行號範圍、`wc -l`、commit hash。
