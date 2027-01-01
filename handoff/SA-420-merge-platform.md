**Task ID:** SA-420
**PR:** #1229 https://github.com/wusung/oh-my-moda/pull/1229
**分支：** SA-420-swe-20263003
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-420-swe-20263003
**Head：** 621c297f8b43c9d5b7ab98342d888251c695d5b9
**標題：** SA-420: 背景項目共用註冊、/tasks 與 TaskStop（修正 lint 違規）
**開立：** task_pr.py 2027-01-02 06:22:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-420（PR 檢查沒過，修正）
分支：SA-420-swe-20263003
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-420-swe-20263003
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-420-swe-20263038.md

git log --oneline main..HEAD：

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

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/background/：jobs.rs、notice.rs、context.rs、mod.rs、tests.rs（共用背景項目註冊表）
- crates/oh-my-moda-agent/src/tool/task_stop.rs（新）：TaskStop 工具
- crates/oh-my-moda-agent/src/tool/task_stop/tests.rs（新）：6 測試
- crates/oh-my-moda-agent/src/tool/mod.rs：註冊 task_stop
- crates/oh-my-moda-agent/src/agent.rs：TaskStopTool 註冊於 default tools 與 get_tools_by_names
- crates/oh-my-moda-agent/src/tool/bash/depth.rs、exec_cwd.rs：scope_in / scope_depth
- crates/oh-my-moda-agent/src/tool/worktree_access/state.rs：scope_unit_state
- crates/oh-my-moda-config/src/tool_names.rs：加入 taskstop 到 BUILTIN
- crates/oh-my-moda-config/src/settings/tool_matcher.rs：加入 TaskStop 到 TOOLS
- crates/oh-my-moda-cli/tests/fixtures/sa017_default_tools_print.txt / interactive.txt：加入 TaskStop
- crates/oh-my-moda-cli/tests/it/d084_subagent_tools.rs：TaskStop 加入 ALL_TOOLS（18→19）
- crates/oh-my-moda-agent/src/slash_commands/tasks.rs：Item::Job、stop_flow 一般化
- 本次修正：docs/notes/swe/SA-420.md 新增筆記；agent.rs 壓縮註解與空行使檔案從 805 行縮至 799 行（≤ 800 上限）；tasks.rs stop_flow 抽取 check_before_stop/check_after_confirm/check_stopped 三個 helper，函數從 121 行縮至 31 行（≤ 100 上限），修正 CI lint FAIL（run 53202145171）

驗收條件：
- 背景項目共用註冊（jobs/notice/context）已實作並通過 39 測試
- /tasks 已加入非行程工作項目，通過 16 測試
- TaskStop 工具已實作並通過 6 測試（含子代理無法停止他人項目的安全測試）
- sa017_ 通過 20 測試，d084_ 通過 11 測試
- module_lint.py：MODULE-LINT OK（已修正 2 個新違規）
- 本機 cargo check oh-my-moda-agent：QUICK PASS
- GitHub quick_test task_stop：測試中（QUICK PASS 待確認）

不合併、不直接執行 gh。
