**Task ID:** MAIN-SYNC-FAIL
**From:** 推進器（scripts/py/main_sync.py，規則 0）
**To:** coordinator
**Assignee:** coordinator
**Background:** 2026-12-15 11:15:08 本機 main 無法自動同步 origin/main（2026-12-10 起推進器規則 0 每 180 秒同步一次；本機 main 落後時推進器與 hooks 會繼續跑舊腳本）。
同一個 origin/main sha 只寫一次；前一版見 `git -C /home/ubuntu/Workspace/oh-my-moda log -p -- handoff/MAIN-SYNC-FAIL-coordinator.md`。
**原因：** 主 working tree 未提交改動擋住本機 main 同步（error: The following untracked working tree files would be overwritten by merge: oh-my-moda/docs/qa/audit/SA-175.md Please move or remove them before you merge. Aborting）：請 triage 清理
**origin/main：** de9884b88f7bd5d93d6b657c8c2b98aa1685c278
**本機 main：** ca7a266959950679a03dbc5e05086205b63667db
**本機有、GitHub 沒有的 commit（前 10）：**
- ca7a2669 OMMD-WATCH: SA-076-swe-ommd ommd 錯誤 HTTP 402 持續超過 818 分鐘，不派新任務，再次回報 triage
- 90548a17 handoff: 自動提交 2 張交接單（pump 規則 11）
- 0f9c7413 handoff: 自動提交 7 張交接單（pump 規則 11）
- 42d43bf0 handoff: 自動提交 3 張交接單（pump 規則 11）
- a39b4bc8 PR-161 SA-070: 合入收尾報告
- 8dd55a9a Accept SA-206-swe-ommd-task-mismatch-defect: PASS（PM 判定）
- 4b1a6e06 handoff: 自動提交 10 張交接單（pump 規則 11）
- 68af8672 PR-156 D-020: 合入收尾報告
**GitHub 有、本機沒有的 commit（前 10）：**
- de9884b8 Merge pull request #163 from wusung/SA-175-qa-audit
- 35f56920 Merge pull request #162 from wusung/SA-058-swe-20261399
- b705ee77 QA audit SA-175: PASS
- a0a25f99 SA-058: --no-chrome 驗收通過，補交 swe 筆記
- 1725c6ed Merge pull request #160 from wusung/SA-175-qa-audit
- f2434437 SA-175: 解決 PR #160 與 main 的衝突，並同步 main 內容（merge，不 rebase）
- 69a2e32a QA audit SA-175: PASS
- 92408645 SA-175: QA audit SA-175 修正：audit 檔末列 AUDIT PASS，移除非本任務異動
- 7c09f070 QA audit SA-175: PASS
**Scope:** 只處理本機 main 與 origin/main 的同步；不得 stash／reset --hard／丟棄主 tree 的未提交改動。
**Acceptance Criteria:** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --short` 與上方兩段 commit 清單，判斷是衝突、未提交改動擋住（would be overwritten）、或主 tree 不在 main／merge 進行中。
2. 依原因裁決（例：未提交改動擋住 → 交 triage／lead 清理該檔；衝突 → 開 worktree 合併後走 PR，或裁決以哪邊為準）；決定與理由寫在 Reply 區。
3. 修好後推進器下一輪自動重試；或手動執行 Acceptance Criteria 的指令並貼輸出。
**Notes:** 本腳本不推送、不 abort 別人的 merge、不碰工作樹的未提交改動。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** PR #163 (SA-175-qa-audit) 已合入 GitHub (de9884b8)，PR 本身成功。本機 main (ca7a2669) 落後 origin/main。主 working tree 有 untracked 檔案 `oh-my-moda/docs/qa/audit/SA-175.md`（`git status --short` 顯示 `??`）擋住 `git merge`（would be overwritten by merge）。根因非 gh 登入／網路／GitHub 分支保護／合併衝突，而是主 tree 有 untracked 檔案。此為技術做法／檔案處置，由 Lead 裁決，不問使用者；不涉及權限、破壞性不可逆操作、碰遠端、資源上限或合約成本，故不上報使用者。需由 lead 指派具體 swe，將 SA-175.md 的 untracked 檔案搬回對應 worktree，然後本機 main 方可同步 origin/main。
**派給誰:** lead（指派具體 swe 清理主 tree SA-175.md untracked 檔案，搬回其 worktree；開 task PR；然後執行 main_sync 同步）
**不需修:** 否（本機 main 仍需同步 origin/main；SA-175.md untracked 檔案必須清理才能 merge）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-SYNC-FAIL-coordinator.md
**預計驗證方式:**
- 確認 oh-my-moda/docs/qa/audit/SA-175.md 的 untracked 檔案已搬回對應 swe worktree（主 tree `git status --short -- oh-my-moda/docs/qa/audit/SA-175.md` 為空）
- 確認該 swe 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR
- 確認 review 通過後 PR 合併，本機 main 與 origin/main 同步（執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`）
- 確認 PR #163 的變更（SA-175 qa audit）已反映在本機 main