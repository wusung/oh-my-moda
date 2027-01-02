**Task ID:** D-447-drive
**PR:** #1242 https://github.com/wusung/oh-my-moda/pull/1242
**分支：** D-447-drive-swe-20263102
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-447-drive-swe-20263102
**Head：** abec423986c05194965a2e1be71224960334f1d4
**標題：** D-447-drive: 持有者通過後立即送合併
**開立：** task_pr.py 2027-01-02 17:32:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純設定：** 是
（crates/ 無改動）

測試輸出摘要：
- scripts/tests/test_d447_drive.py 新增 6 個 D-447-drive 測試（持有者 APPROVED 立即送 platform 合併指令、合併指令排同一 pane 推送清單最前、--status conflict/暫緩合併不呼叫 release_slot、不刪狀態檔），與既有 test_merge_check.py（21）／test_task_merge.py（58）全通過，共 64。
- 本機不跑 cargo，不呼叫真實 gh 寫入；不碰 crates/、不碰 handoff/。

修法：
1. scripts/py/pr_pump.py scan：持有者一判 PR APPROVED 就立即輸出 platform 合併指令（merge_push 插入出列最前），不等整輪；檢查通過到 platform 收到指令 ≤5 分鐘；合併仍只由 platform 執行 pr-merge.sh。
2. pump.sh/pr_pump.py：合併指令排在同一 pane 推送清單最前面（每輪每 pane 只收一則）。
3. scripts/py/pr_merge.py：release_slot 在 --status 與唯讀模式下不得呼叫（conflict、暫緩合併兩處），不新增/改寫任何狀態檔。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-447-drive-swe-20263102 log --oneline main..HEAD：
5f807361bd D-447-drive: 持有者通過後立即送合併，release_slot 不碰唯讀模式

驗收條件（D-447-drive 交接單）：
- [x] worker 逐支檢查之間回頭查目前名額持有者，APPROVED 立即寫出並送合併指令（≤5 分鐘到 platform）
- [x] 合併指令排在同一 pane 推送清單最前面（每輪每 pane 只收一則）
- [x] release_slot 在 --status 與唯讀模式下不得呼叫（conflict、暫緩合併兩處）
- [ ] 本單 ## Reply 執行結果（待開 PR 後補寫）

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #1242 c5131423f78700debed3424bb6840b7795923115（pr_merge.py）
