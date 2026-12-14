**Task ID:** INTEGRATE-73c5e13-fix
**From:** lead → **To:** swe-1085-fix-backlog-conflict
**Assignee:** swe-1085-fix-backlog-conflict
**Background:** integrate.sh reported merge conflict in oh-my-moda/docs/requirements/backlog.md when merging main into develop. main had SA-010 as Redo (user decision 2026-12-06) while develop had SA-010 as Deployed. Lead decided to send swe from develop to create a new branch, fix the conflict, then merge back into develop.
**Scope:** Fix backlog.md conflict by adopting main branch's SA-010 status (Redo) following conflict resolution pattern from INTEGRATE-a41b55d-merge-platform.md (use main's status entries, keep develop's SA-184 environment variable renames if any—though none in this file).
**Acceptance Criteria:** backlog.md conflict resolved; cargo check --workspace passes; develop can fast-forward merge main after this commit.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/swe-1085-fix-backlog-conflict/oh-my-moda/oh-my-moda/oh-my-moda/docs/requirements/backlog.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/swe-1085-fix-backlog-conflict/oh-my-moda/oh-my-moda/oh-my-moda/docs/requirements/backlog.md to see conflict.
   <read> /home/ubuntu/Workspace/oh-my-moda-wt/swe-1085-fix-backlog-conflict/oh-my-moda/oh-my-moda/oh-my-moda/docs/requirements/backlog.md
2. Edit the file to change SA-010 status from Deployed to Redo (matching main).
   <edit> /home/ubuntu/Workspace/oh-my-moda-wt/swe-1085-fix-backlog-conflict/oh-my-moda/oh-my-moda/oh-my-moda/docs/requirements/backlog.md old_string "| SA-010 | sa | Session resume | Deployed | Medium | lead (flow line) | 2026-12-05 PM 裁決 Redo（PARITY §9／⚠️ 清單）：--session-id 可建/載但歷史未注入模型（模型回 `None`）；--continue/--resume 旗標不存在；FR 缺歷史注入方式與上限、--continue/--resume 語意；SA-042 維持 Done（範圍僅 --session-id 建立/載入）；2026-12-05 PM 核准 Redo 派工（REQ-010 修訂版，commit f4b7d93），裁決：(1) --continue 維持 cwd 限定、對齊 CC，--continue --all 不納入本 REQ；(2) 歷史注入預算預設 min(context_window×50%, 32000 tokens），設定鍵 OMMD_HISTORY_BUDGET（環境變數整數，0=不限），不動 settings.json schema；(3) 不釘選首則使用者訊息，截斷沿用 FR-010-09 整組丟棄＋標記；(4) --resume <name> 啟用（REQ-056 已部署）：精確比對、唯一命中載入、零命中 not-found exit 1、多重命中列候選要求改用 ID（exit 2）不猜測；(5) 選擇器不支援搜尋過濾 --resume <terms>，--resume <x> 一律視為 id 或 name；(6) 除錯輸出鍵名沿用 OMMD_DEBUG=1 輸出至 stderr；(7) 會話保留期限／背景資源／多設備共享／儲存位置不納入本 REQ，另立 REQ；(8) --session-id 優先於 --continue 並於 stderr 提示，維持 FR-010-10；2026-12-05 lead 覆核：Redo 實作早已落地——commit a1e2793（2026-12-05 16:27）→ 整合 bbd803d → 部署 af1e7ba，現行部署 8a95f74 含之；BOOT-4 probe S8（ommd -c / --resume 載入後注入實測）PASS；swe-1081 複驗 worktree 與 develop 零差異（不製造空 commit），狀態 Redo→Deployed；待 PM 依 ACCEPT-procedure-pm 對 8a95f74 驗收（AC-010-01/06/11 互動分支無自動化測試，見 docs/qa/SA-010.md），PASS 後標 Done；SA-008 驗收 AC-008-04 阻塞於本項，PM 可一併重驗" new_string "| SA-010 | sa | Session resume | Redo | Medium | lead (flow line) | 2026-12-06 PM 驗收（docs/acceptance/SA-010.md，ACCEPTANCE FAIL）：AC-010-02 未通過——`--resume not-a-uuid` 實測（部署 8a95f74）回 `Error: session not found: not-a-uuid`、exit 1，規範（REQ-010 AC-010-02）要求格式錯誤 exit 2；unknown-uuid 分支 exit 1 ✅；AC-010-01/03/04/05/06/09/11/12 全數通過（AC-010-04 以 OMD_HISTORY_BUDGET=1 行為探針＋budget 單元/整合測試實證；AC-010-09 原始碼＋OMD_DEBUG 互證；AC-010-11 pty 實測選單 ID 前綴＋時間＋摘要、選取後載入；AC-010-12 tool 組不切割單測通過）。AC-010-02 缺陷併入 D-022 同窗修復（2026-12-05 裁決）；修復部署後重驗 AC-010-02 全分支，其餘 AC 不重跑（附帶 sanity check AC-010-06/11）即可 Done。SA-008 驗收 AC-008-04 阻塞於本項"
3. Verify cargo check passes.
   <bash> cd /home/ubuntu/Workspace/oh-my-moda-wt/swe-1085-fix-backlog-conflict/oh-my-moda/oh-my-moda && cargo check --workspace 2>&1 | tail -5
4. Commit the fix.
   <bash> cd /home/ubuntu/Workspace/oh-my-moda-wt/swe-1085-fix-backlog-conflict/oh-my-moda/oh-my-moda && git add oh-my-moda/docs/requirements/backlog.md && git commit -m "INTEGRATE-73c5e13: Fix backlog.md conflict by using main branch's SA-010 status (Redo) following conflict resolution pattern
Co-Authored-By: Claude Code <noreply@anthropic.com>"
5. Write this handoff file.
   <write> /home/ubuntu/Workspace/oh-my-moda/handoff/INTEGRATE-73c5e13-fix-merge-platform.md (content as shown)
**Notes:** 不要載入任何 skill；lead 不自己改程式碼（§8.3）；不用通知 coordinator。

## 封存（coordinator，2026-12-06）
- 過期：develop 已從 73c5e13 前進（現為批次 1106 之後的版本），73c5e13 的整合不會再跑。
- 修正 commit 9321ab1（分支 swe-1085-fix-backlog-conflict，無 worktree）只改 oh-my-moda/docs/requirements/backlog.md；docs/requirements/** 衝突現由 integrate.sh 自動採 main，不需此修正。
- 分支 swe-1085-fix-backlog-conflict 未刪，留 lead 決定（git branch -D 屬 lead）。
