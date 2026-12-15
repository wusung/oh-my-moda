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
