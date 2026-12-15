**Task ID:** MAIN-SYNC-FAIL
**From:** 推進器（scripts/py/main_sync.py，規則 0）
**To:** coordinator
**Assignee:** coordinator
**Background:** 2026-12-15 10:23:21 本機 main 無法自動同步 origin/main（2026-12-10 起推進器規則 0 每 180 秒同步一次；本機 main 落後時推進器與 hooks 會繼續跑舊腳本）。
同一個 origin/main sha 只寫一次；前一版見 `git -C /home/ubuntu/Workspace/oh-my-moda log -p -- handoff/MAIN-SYNC-FAIL-coordinator.md`。
**原因：** 主 working tree 未提交改動擋住本機 main 同步（error: Your local changes to the following files would be overwritten by merge: oh-my-moda/docs/requirements/backlog.md Please commit your changes or stash them before you merge. Aborting）：請 triage 清理
**origin/main：** 4f380dbf7dc733e0605d7a4af99e09a7377000cf
**本機 main：** 6e6c32c4da557b2c604d33a5c1b3616608291a25
**本機有、GitHub 沒有的 commit（前 10）：**
- 6e6c32c4 handoff: 自動提交 4 張交接單（pump 規則 11）
- a235cd9e handoff: 自動提交 6 張交接單（pump 規則 11）
- 18f202e7 OMMD-WATCH: SA-076-swe-ommd ommd 錯誤 HTTP 402 持續超過 755 分鐘，不派新任務，再次回報 triage
- 369be81c handoff: SA-070 task PR #161 紀錄（backlog 延期排除）
**GitHub 有、本機沒有的 commit（前 10）：**
- 4f380dbf Merge pull request #161 from wusung/SA-070-backlog-exclude
- cefe72b6 backlog: SA-070 延期到下一版（排除）
- 68451507 Merge pull request #158 from wusung/SA-048-backlog-status-correction
- 64b7bf0b backlog: SA-048、SA-216 改回 In Progress（每日 Done 稽核裁決）
**Scope:** 只處理本機 main 與 origin/main 的同步；不得 stash／reset --hard／丟棄主 tree 的未提交改動。
**Acceptance Criteria:** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --short` 與上方兩段 commit 清單，判斷是衝突、未提交改動擋住（would be overwritten）、或主 tree 不在 main／merge 進行中。
2. 依原因裁決（例：未提交改動擋住 → 交 triage／lead 清理該檔；衝突 → 開 worktree 合併後走 PR，或裁決以哪邊為準）；決定與理由寫在 Reply 區。
3. 修好後推進器下一輪自動重試；或手動執行 Acceptance Criteria 的指令並貼輸出。
**Notes:** 本腳本不推送、不 abort 別人的 merge、不碰工作樹的未提交改動。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** PR #161 (SA-070-backlog-exclude) 已合入 GitHub (4f380dbf)，本機 main (6e6c32c4) 落後 origin/main。主 working tree 未提交改動（oh-my-moda/docs/requirements/backlog.md，`git status --short` 顯示 M）擋住 `git merge`（would be overwritten by merge）。GitHub 有、本地沒有的 commit：4f380dbf (PR #161)、cefe72b6 (backlog: SA-070 延期到下一版)、68451507 (PR #158)、64b7bf0b (backlog: SA-048、SA-216 改回 In Progress)。此為技術做法／檔案處置，由 Lead 裁決，不問使用者；不涉及權限、破壞性不可逆操作、碰遠端、資源上限或合約成本，故不上報使用者。需由 lead 指派具體 swe，將 backlog.md 的未提交改動搬回對應 worktree，然後本機 main 方可同步 origin/main。
**派給誰:** lead（指派具體 swe 清理主 tree backlog.md 未提交改動，搬回其 worktree；開 task PR；然後執行 main_sync 同步）
**不需修:** 否（本機 main 仍需同步 origin/main；backlog.md 未提交改動必須清理才能 merge）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-SYNC-FAIL-coordinator.md
**預計驗證方式:**
- 確認 oh-my-moda/docs/requirements/backlog.md 的未提交改動已搬回對應 swe worktree（主 tree `git status --short -- oh-my-moda/docs/requirements/backlog.md` 為空）
- 確認該 swe 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR
- 確認 review 通過後 PR 合併，本機 main 與 origin/main 同步（執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`）
- 確認 PR #161 的變更（SA-070 backlog 延期排除）已反映在本機 main
