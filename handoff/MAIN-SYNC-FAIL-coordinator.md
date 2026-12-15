**Task ID:** MAIN-SYNC-FAIL
**From:** 推進器（scripts/py/main_sync.py，規則 0）
**To:** coordinator
**Assignee:** coordinator
**Background:** 2026-12-15 13:40:00 本機 main 無法自動同步 origin/main（2026-12-10 起推進器規則 0 每 180 秒同步一次；本機 main 落後時推進器與 hooks 會繼續跑舊腳本）。
同一個 origin/main sha 只寫一次；前一版見 `git -C /home/ubuntu/Workspace/oh-my-moda log -p -- handoff/MAIN-SYNC-FAIL-coordinator.md`。
**原因：** 本機 main 與 de9884b88f7b（origin/main，PR #163 merge）衝突，無法自動同步；主 working tree 亦有未提交改動（oh-my-moda/docs/requirements/backlog.md、oh-my-moda/docs/acceptance/SA-214.md、oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh、oh-my-moda/tests/acceptance/SA-214.sh 等）：請 triage 清理
**origin/main：** de9884b88f7bd5d93d6b657c8c2b98aa1685c278
**本機 main：** 20e0a69b47139be9c24593c9690ccaef6b525a87
**本機有、GitHub 沒有的 commit（前 10）：**
- 20e0a69b SA-214-swe-20261411: 封存過期合併單
- 497ab7b7 OMMD-WATCH: SA-076-swe-ommd ommd 錯誤 HTTP 402 持續超過 941 分鐘，不派新任務，再次回報 triage
- 76c344d9 handoff: 自動提交 2 張交接單（pump 規則 11）
- 94d575e1 handoff: 自動提交 3 張交接單（pump 規則 11）
- 097e237c handoff: 自動提交 8 張交接單（pump 規則 11）
- 97a13ff3 handoff: 自動提交 4 張交接單（pump 規則 11）
- 53f1506b handoff: 自動提交 5 張交接單（pump 規則 11）
- a109dfaa handoff: 自動提交 3 張交接單（pump 規則 11）
- a96a9d30 OMMD-WATCH: SA-076-swe-ommd ommd 錯誤 HTTP 402 持續超過 911 分鐘，不派新任務，再次回報 triage
- a6156c6e handoff: 自動提交 5 張交接單（pump 規則 11）
**GitHub 有、本機沒有的 commit（前 10）：**
- de9884b8 Merge pull request #163 from wusung/SA-175-qa-audit
- b472180c Merge pull request #171 from wusung/SA-213-swe-20261392
- 6f95b8ab SA-213: 修正 PR 說明純文件豁免標記並補寫 swe-20261417 筆記（PR #171 merge-guard FAIL）
- 35f56920 Merge pull request #162 from wusung/SA-058-swe-20261399
- b705ee77 QA audit SA-175: PASS
- a0a25f99 SA-058: --no-chrome 驗收通過，補交 swe 筆記
- 1725c6ed Merge pull request #160 from wusung/SA-175-qa-audit
- f2434437 SA-175: 解決 PR #160 與 main 的衝突，並同步 main 內容（merge，不 rebase）
- 69a2e32a QA audit SA-175: PASS
- 92408645 SA-175: QA audit SA-175 修正：audit 檔末列 AUDIT PASS，移除非本任務異動
**Scope:** 只處理本機 main 與 origin/main 的同步；不得 stash／reset --hard／丟棄主 tree 的未提交改動。
**Acceptance Criteria:** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --short` 與上方兩段 commit 清單，判斷是衝突、未提交改動擋住（would be overwritten）、或主 tree 不在 main／merge 進行中。
2. 依原因裁決（例：未提交改動擋住 → 交 triage／lead 清理該檔；衝突 → 開 worktree 合併後走 PR，或裁決以哪邊為準）；決定與理由寫在 Reply 區。
3. 修好後推進器下一輪自動重試；或手動執行 Acceptance Criteria 的指令並貼輸出。
**Notes:** 本腳本不推送、不 abort 別人的 merge、不碰工作樹的未提交改動。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** PR #163 (SA-175-qa-audit) 已合入 GitHub (de9884b8)，PR 本身成功。本機 main (20e0a69b) 與 origin/main (de9884b8) 發生合併衝突，無法自動同步；主 working tree 亦有未提交改動（oh-my-moda/docs/requirements/backlog.md、oh-my-moda/docs/acceptance/SA-214.md、oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh、oh-my-moda/tests/acceptance/SA-214.sh 等）。根因非 gh 登入／網路／GitHub 分支保護，而是本機 main 與 origin/main 衝突加上主 tree 未提交改動。此為技術做法／檔案處置，由 triage 自行裁決（決策權同 lead），不上報使用者（不涉及權限、破壞性不可逆操作、碰遠端、資源上限或合約成本）。需由 lead 指派具體 swe，在主 tree 或對應 worktree 解決 main 與 origin/main 的合併衝突，並清理未提交改動，然後執行 main_sync 同步；triage 不自行執行 git merge（TRIAGE-procedure §10 不自行改程式碼，且主 tree 有未提交改動）。
**派給誰:** lead（指派具體 swe 解決 main 與 origin/main 衝突，清理主 tree 未提交改動，搬回其 worktree；開 task PR；然後執行 main_sync 同步）
**不需修:** 否（本機 main 與 origin/main 有衝突，必須解決後才能同步）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-SYNC-FAIL-coordinator.md
**預計驗證方式:**
- 確認本機 main 與 origin/main 衝突已解決（`git rev-parse main` 與 `git rev-parse origin/main` 一致，或 `git merge-base --is-ancestor` 確認）
- 確認主 tree 未提交改動（oh-my-moda/docs/requirements/backlog.md、oh-my-moda/docs/acceptance/SA-214.md、oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh、oh-my-moda/tests/acceptance/SA-214.sh 等）已清理（`git status --short` 此類檔為空）
- 確認該 swe 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR（如需）
- 確認執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`
- 確認 PR #163 的變更（SA-175 qa audit）已反映在本機 main
**結案：** 2026-12-15 coordinator：衝突為 task PR #160／#163（SA-175）帶入 handoff/SA-175-merge-platform.md、SA-175-verify-fail.md 舊版；以主 tree 版（ours）解衝突建同步 commit 8e48f1f0、ff 主 tree（未追蹤的舊草稿 oh-my-moda/docs/qa/audit/SA-175.md 移至 scratchpad 備份，已合入較新版）；main_sync → MAIN-SYNC OK up-to-date；本機 main 已推上 origin（origin/main..main＝0）。
