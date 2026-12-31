**Task ID:** MAIN-SYNC-FAIL
**From:** 推進器（scripts/py/main_sync.py，規則 0）
**To:** coordinator
**Assignee:** coordinator
**Background:** 2026-12-31 07:57:10 本機 main 無法自動同步 origin/main（2026-12-10 起推進器規則 0 每 180 秒同步一次；本機 main 落後時推進器與 hooks 會繼續跑舊腳本）。
同一個 origin/main sha 只寫一次；前一版見 `git -C /home/ubuntu/Workspace/oh-my-moda log -p -- handoff/MAIN-SYNC-FAIL-coordinator.md`。
**原因：** 主 working tree 未提交改動擋住本機 main 同步（error: Your local changes to the following files would be overwritten by merge: scripts/tests/test_work_time.py Please commit your changes or stash them before you merge. Aborting）：請 triage 清理
**origin/main：** 4fb9e05124a1a776302f5798eec623a05de4ddda
**本機 main：** 90f2c42fe28a0f131994a166b35945ba8b62870e
**本機有、GitHub 沒有的 commit（前 10）：**
- 90f2c42fe D-337 backlog：PR #1055 已合入 main afd6708be，等部署驗收
**GitHub 有、本機沒有的 commit（前 10）：**
- 4fb9e0512 Merge pull request #1046 from wusung/D-334-work-time
- ca76f9f39 D-334: 補寫 swe-20262718 修正筆記
- 70fcf12b0 flow: work_time.py 修正 claude ts_method 與 report 格式（修復 test_work_time 失敗）\n\n- claude_session 設置 ts_method="legacy"（Claude Code 使用舊間隔算法）\n- test_work_time.py 調整匹配方式：line.startswith("| nim/x |") → "| nim/x |" in line（因 report() 新增「算法」欄，表格格式已變）\n\nCo-Authored-By: Claude Code <noreply@anthropic.com>
- fc56dfa01 flow: work_time.py 支援 D-334 時間戳耗時算法（coordinator 流程腳本）\n\nscripts/py/work_time.py 改用 ommd messages.jsonl 的 timestamp 欄位計算模型與工具耗時（D-334 已部署）：\n- epoch() 支援數字 timestamp（goal 事件，不可改型別）與 ISO 字串\n- ommd_sessions() 自動偵測 messages.jsonl 是否有 timestamp：有則用相鄰間隔算法（assistant→模型，tool_result→工具），無則用舊算法（api_duration_ms＋patrol.log overlap）\n- 新增 ts_method 欄位：timestamp／legacy／mixed，兩種算法結果分開標示，不可混在同一欄比較\n- report() 表頭新增「算法」欄，按 ts_method 分組顯示；--list 同樣輸出 ts_method\n- 舊紀錄無 timestamp 時仍用現在的算法，goal 事件的 timestamp 是數字，另外處理（跳過間隔計算）\n\nCo-Authored-By: Claude Code <noreply@anthropic.com>
**Scope:** 只處理本機 main 與 origin/main 的同步；不得 stash／reset --hard／丟棄主 tree 的未提交改動。
**Acceptance Criteria:** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --short` 與上方兩段 commit 清單，判斷是衝突、未提交改動擋住（would be overwritten）、或主 tree 不在 main／merge 進行中。
2. 依原因裁決（例：未提交改動擋住 → 交 triage／lead 清理該檔；衝突 → 開 worktree 合併後走 PR，或裁決以哪邊為準）；決定與理由寫在 Reply 區。
3. 修好後推進器下一輪自動重試；或手動執行 Acceptance Criteria 的指令並貼輸出。
**Notes:** 本腳本不推送、不 abort 別人的 merge、不碰工作樹的未提交改動。

## Reply
