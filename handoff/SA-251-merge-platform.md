**Task ID:** SA-251
**PR:** #399 https://github.com/wusung/oh-my-moda/pull/399
**分支：** SA-251-swe-20261838
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-251-swe-20261838
**Head：** b07bf688373202a40a59b017e9f62ac4ebcc20bc
**標題：** SA-251: Task management
**開立：** task_pr.py 2026-12-19 21:51:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-251 Task management（待辦事項 todo）

Task ID: SA-251
Branch: SA-251-swe-20261838
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-251-swe-20261838/oh-my-moda
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-251-swe-20261838.md
Commits (main..HEAD):
b07bf6883 SA-251: 任務管理（待辦事項 todo）

Files changed:
- crates/oh-my-moda-agent/src/agent.rs (+5/-1)
- crates/oh-my-moda-agent/src/cli_session_store.rs (+6)
- crates/oh-my-moda-agent/src/lib.rs (+1)
- crates/oh-my-moda-agent/src/todo.rs (new, 199 lines)
- crates/oh-my-moda-agent/src/todo/tests.rs (new, 107 lines)
- crates/oh-my-moda-agent/src/tool/mod.rs (+2)
- crates/oh-my-moda-agent/src/tool/todo.rs (new, 171 lines)
- crates/oh-my-moda-agent/src/tool/todo/tests.rs (new, 105 lines)
- crates/oh-my-moda-cli/src/app.rs (+1)
- crates/oh-my-moda-cli/src/commands/todo.rs (new, 139 lines)
- crates/oh-my-moda-cli/src/commands/todo/tests.rs (new, 93 lines)

Why: 實作 REQ-241：ommd 在會話中維護待辦事項列表（待辦／進行中／已完成），由 todowrite 工具與 ommd todo 子命令操作，清單寫在會話狀態中 (SessionRecord.todos)，不依賴外部服務（NFR-241-01）。

Acceptance Criteria: 依 REQ-241 FR-241-04 / AC-241-03，待辦可新增、標記完成、主動建議標記完成。

沿用模組化規則：新增單一檔，測試放對應 tests.rs，不動既有實作檔。
