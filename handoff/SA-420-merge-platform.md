**Task ID:** SA-420
**PR:** #1229 https://github.com/wusung/oh-my-moda/pull/1229
**分支：** SA-420-swe-20263003
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-420-swe-20263003
**Head：** 3d643c43441ee3fb3428d913c55fc40478616e7b
**標題：** SA-420: 背景項目共用註冊、/tasks 與 TaskStop
**開立：** task_pr.py 2027-01-02 05:26:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-420（PR 2）
分支：SA-420-swe-20263003
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-420-swe-20263003
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-420-swe-20263003.md

git log --oneline main..HEAD：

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

驗收條件：
- 背景項目共用註冊（jobs/notice/context）已實作並通過 39 測試
- /tasks 已加入非行程工作項目，通過 16 測試
- TaskStop 工具已實作並通過 6 測試（含子代理無法停止他人項目的安全測試）
- sa017_ 通過 20 測試，d084_ 通過 11 測試
- module_lint.py：MODULE-LINT OK
- 純設定任務加「**純設定：** 是」

不合併、不直接執行 gh。
