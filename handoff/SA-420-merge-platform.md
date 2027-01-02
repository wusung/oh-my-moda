**Task ID:** SA-420
**PR:** #1229 https://github.com/wusung/oh-my-moda/pull/1229
**分支：** SA-420-swe-20263003
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-420-swe-20263003
**Head：** e96a7bb9fe9433aed13cd143a3cadf9e7efa1020
**標題：** SA-420: 修正 CI NEWFAIL（TaskStop 欄位與 /tasks 選單測試斷言）
**開立：** task_pr.py 2027-01-02 09:03:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-420（PR 檢查沒過，修正）
分支：SA-420-swe-20263003
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-420-swe-20263003
退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-420-verify-fail.md（CI lint 已在 621c297f8b 修正；review agent FAIL 在 41603966bc 修正；本次修正 CI NEWFAIL run 53215797602）

本次修正：
- crates/oh-my-moda-config/src/permission_rules/param.rs：FIELDS 表補登 taskstop.task_id（新 TaskStop 工具欄位），使 field_tables_cover_every_tool_schema 通過。
- crates/oh-my-moda-cli/tests/it/d337_background_notice.rs：開選單斷言由「背景命令（x 停止」改為「背景項目（x 停止」。
- crates/oh-my-moda-cli/tests/it/sa191_seg2_tasks_menu.rs：MENU_TITLE 與空清單提示改為「背景項目」/「沒有背景項目。」（SA-420 步驟 3 將 /tasks 標題改為「背景項目」，D-337 與 SA-191 的測試未同步）。
- docs/notes/swe/SA-420.md：補寫 ## 2027-01-02 swe-20263051 筆記（退回結果、根因、教訓）。

git log --oneline main..HEAD：
e96a7bb9fe SA-420: 修正 CI NEWFAIL（TaskStop 欄位未登記；/tasks 選單字串與測試斷言不一致）
41603966bc SA-420: 子代理結束時同步停止 tasks 註冊表中的背景命令（修復 review agent FAIL）
621c297f8b SA-420: 修正 module_lint 違規（agent.rs 行數超標、stop_flow 函數過長）
3d643c4344 SA-420: 修正 TaskStop 啟動者檢查與錯誤回傳（lead 審查 e224420d06 退回 3 項）
e224420d06 SA-420: task_stop 測試持 TEST_LOCK 避免跨測試 JOBS 汙染
a40d767e98 SA-420: 步驟 4 TaskStop 工具
c2328dc469 SA-420: 修正 lead 審查 7520cd3649 退回的 3 項
7520cd3649 SA-420: 步驟 3 /tasks 加入非行程工作項目
2ee58a40d2 SA-420: 修正 lead 審查 c0a8d7faa6 退回的第 2、3 項
c0a8d7faa6 SA-420: 修正 lead 審查 6ba428c2c3 退回的 3 項
6ba428c2c3 SA-420: 步驟 2 將呼叫端改用 background::*
5f3a30435a SA-420: 步驟 2 前置修正（wait_change/stop/start/stop_matching/job_handles）
1b438b04f7 SA-420: 修正 stop_actually_drops_future 測試：先 yield 讓任務註冊 waker
73867cc78e SA-420: 修正 stop_actually_drops_future 測試等待方式
0398f5f7a8 SA-420: 修正 lead 複審 c2106493b9 退回的 3 項
c2106493b9 SA-420: 寫入交接單 Reply 與執行結果
3ea4060b21 SA-420: 修正背景測試兩處
b89b2e2d9f SA-420: 背景項目共用註冊（jobs/notice/context），修正 lead 審查 5 項
9c268f76c3 SA-420: 背景項目共用註冊（jobs/notice/context），無呼叫端

驗收條件：
- review agent FAIL 項目修正：SubagentRunGuard Drop 時同時停止 tasks 與 jobs 註冊表中該子代理擁有的項目，既存行為恢復（41603966bc）。
- quick_test test oh-my-moda-agent --lib field_tables：QUICK PASS（run 53225914961）。
- quick_test test oh-my-moda-agent --lib stop_owned_by_sync：QUICK PASS（run 53226266569，2 測試通過）。
- module_lint：本次未改 agent.rs、slash_commands/tasks.rs，無新違規。

不合併、不直接執行 gh；推進器規則 10b-pr 開 review tab 審查後再合併。

**已合入：** PR #1229 2e6f8a1cb5918df4d02d4a93f2a8f466adff6d61（pr_merge.py）
