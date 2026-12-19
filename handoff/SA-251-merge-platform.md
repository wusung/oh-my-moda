**Task ID:** SA-251
**PR:** #399 https://github.com/wusung/oh-my-moda/pull/399
**分支：** SA-251-swe-20261838
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-251-swe-20261838
**Head：** b07bf688373202a40a59b017e9f62ac4ebcc20bc
**標題：** SA-251: Task management
**開立：** task_pr.py 2026-12-19 21:48:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-251 Task management（待辦事項 todo）

派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-251-swe-20261838.md
Task ID：SA-251（Pending，P2，lead flow line）
REQ：docs/requirements/sa/REQ-241-task-management.md
依賴：REQ-010 / REQ-022
分支：SA-251-swe-20261838
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-251-swe-20261838/oh-my-moda
HEAD：b07bf6883

git log --oneline main..HEAD：
b07bf6883 SA-251: 任務管理（待辦事項 todo）

改了哪些檔與原因：
- crates/oh-my-moda-agent/src/todo.rs（新）：待辦事項網域模組，TodoList 建立／標記完成／移除，JSON 序列化到會話記錄。
- crates/oh-my-moda-agent/src/todo/tests.rs（新）：待辦清單與會話讀寫的單元測試。
- crates/oh-my-moda-agent/src/tool/todo.rs（新）：todowrite 工具，依 OMMD_SESSION_ID 會話綁定讀寫待辦。
- crates/oh-my-moda-agent/src/tool/todo/tests.rs（新）：todowrite 工具測試。
- crates/oh-my-moda-agent/src/tool/mod.rs：註冊 todo 模組與 TodoWrite 重出。
- crates/oh-my-moda-agent/src/agent.rs：在預設工具集與 get_tools_by_names 註冊 todowrite。
- crates/oh-my-moda-agent/src/core_system_prompt.rs：系統提示詞加入待辦維護與主動建議標記完成（REQ-241 FR-241-04 / AC-241-03）。
- crates/oh-my-moda-agent/src/cli_session_store.rs：SessionRecord 新增 todos 欄位（NFR-241-01：會話狀態，非外部服務）。
- crates/oh-my-moda-agent/src/lib.rs：宣告 pub mod todo。
- crates/oh-my-moda-cli/src/commands/todo.rs（新）：ommd todo 子命令（list/create/mark-complete/remove）。
- crates/oh-my-moda-cli/src/commands/todo/tests.rs（新）：子命令測試。
- crates/oh-my-moda-cli/src/commands/mod.rs：註冊 todo 子命令模組（字母序）。
- crates/oh-my-moda-cli/src/args.rs：Commands enum 新增 Todo(TodoCommand)。
- crates/oh-my-moda-cli/src/commands/dispatch.rs：run_command 分派 Todo。
- crates/oh-my-moda-cli/src/app.rs：SessionRecord 新增 todos 欄位初始化。

驗收條件（REQ-241 AC）：
- AC-241-01：使用者說「我需要先建立一個檔案」，待辦清單保留「建立一個檔案」項目。
- AC-241-02：完成後標記為 completed。
- AC-241-03：步驟完成時主動建議標記為完成（核心系統提示詞指引）。
NFR-241-01：待辦清單儲存在會話狀態，不依賴外部服務。
NFR-241-03：cargo test --workspace 全綠（本機已通過，CI 為最終判定）。

本機已跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 皆通過。
