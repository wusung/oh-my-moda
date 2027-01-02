**Task ID:** MAIN-SYNC-FAIL
**From:** 推進器（scripts/py/main_sync.py，規則 0）
**To:** coordinator
**Assignee:** coordinator
**Background:** 2027-01-02 14:54:11 本機 main 無法自動同步 origin/main（2026-12-10 起推進器規則 0 每 180 秒同步一次；本機 main 落後時推進器與 hooks 會繼續跑舊腳本）。
同一個 origin/main sha 只寫一次；前一版見 `git -C /home/ubuntu/Workspace/oh-my-moda log -p -- handoff/MAIN-SYNC-FAIL-coordinator.md`。
**原因：** 主 working tree 未提交改動擋住本機 main 同步（error: Your local changes to the following files would be overwritten by merge: docs/usage.md Please commit your changes or stash them before you merge. Aborting）：請 triage 清理
**origin/main：** db55f19c1328ea5ae7a72b12630cf4e0fdce041f
**本機 main：** 607629667e972abef0f04e059783adbcfe85c281
**本機有、GitHub 沒有的 commit（前 10）：**
- 607629667e 驗收回歸 897ed6509e: FAIL 42
- 69b6cc8d08 handoff: 自動提交 4 張交接單（pump 規則 11）
**GitHub 有、本機沒有的 commit（前 10）：**
- db55f19c13 Merge pull request #1209 from wusung/SA-416-swe-20262775
- f313052875 Merge branch 'main' into SA-416-swe-20262775
- 7c31ef2914 SA-416: 補 2027-01-01 swe-20263002 修正筆記（main 衝突退回項目、根因、教訓）
- d29e492c8b Merge branch 'main' into SA-416-swe-20262775
- cbc4c18e71 Merge branch 'main' into SA-416-swe-20262775
- 4cc699bf46 SA-416: 移除進 PR 的 handoff 交接單，補修正單筆記
- 01c8ca811c SA-416: 合併 main 並解決衝突（handoff 與 tests/it/main.rs 註冊模組）
- 1c8991123f SA-416: 回報放行完成，PR #1209 已開，等待審查與 CI
- 91a636b3fb Merge branch 'TESTLIST-anchors' into SA-416-swe-20262775
- d29c4990f5 Merge branch 'main' into SA-416-swe-20262775
**Scope:** 只處理本機 main 與 origin/main 的同步；不得 stash／reset --hard／丟棄主 tree 的未提交改動。
**Acceptance Criteria:** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --short` 與上方兩段 commit 清單，判斷是衝突、未提交改動擋住（would be overwritten）、或主 tree 不在 main／merge 進行中。
2. 依原因裁決（例：未提交改動擋住 → 交 triage／lead 清理該檔；衝突 → 開 worktree 合併後走 PR，或裁決以哪邊為準）；決定與理由寫在 Reply 區。
3. 修好後推進器下一輪自動重試；或手動執行 Acceptance Criteria 的指令並貼輸出。
**Notes:** 本腳本不推送、不 abort 別人的 merge、不碰工作樹的未提交改動。

## Reply
