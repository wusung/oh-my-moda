**Task ID:** SA-195
**PR:** #1240 https://github.com/wusung/oh-my-moda/pull/1240
**分支：** SA-195-swe-20263081
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081
**Head：** 4929f7aef335bc89480871666dae815308e637a7
**標題：** SA-195: Task 工具與持久化（第 1 批）
**開立：** task_pr.py 2027-01-02 13:59:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-195
**分支:** SA-195-swe-20263081
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-195-swe-20263081
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-195-swe-20263081.md

`git log --oneline main..HEAD`：
```
4929f7aef3 SA-195: TaskCreate/TaskGet/TaskUpdate/TaskList 工具與持久化（第 1 批）
```

改了哪些檔與原因：
- `agent/src/tool/task/mod.rs`（新）：模組匯出，一工具一檔，字母序登記 `pub mod task;` 與 `TaskCreate` 重出。
- `agent/src/tool/task/task_create.rs`（新）：`TaskCreate`，輸入 {subject, description?, activeForm?}，輸出 {task:{id, subject}}，id 系統指派。
- `agent/src/tool/task/task_get.rs`（新）：`TaskGet`，輸入 {taskId}，輸出完整 task。
- `agent/src/tool/task/task_update.rs`（新）：`TaskUpdate`，輸入 {taskId/id, status?, subject?, description?, activeForm?/active_form?}，容錯修復。
- `agent/src/tool/task/task_list.rs`（新）：`TaskList`，無輸入，輸出全部未刪除 task 摘要。
- `agent/src/tool/task/task_store.rs`（新）：持久化 `~/.ommd/tasks/<name>/<id>.json`，schema_version、tmp＋rename、fc4 flock 鎖，id 單調遞增不重複，status=Deleted 刪檔。
- `agent/src/tool/task/tests.rs`（新）：單元測試（safe_name、create/read/update/list 週期、別名修復）。
- `agent/src/agent.rs`（改，0 行淨增）：以「一行換一行」方式把 `TodoWrite` 註冊換成 `TaskCreate`（import 與 `get_ommd_default_tools` 各換一行，保持 800 行上限不淨增）。
- `agent/src/tool/mod.rs`（改）：加 `pub mod task;` 與 `pub use task::task_create::TaskCreate;`（字母序）。
- `agent/tests/it/main.rs`（改）：字母序加 `mod sa195_task_tools;`。
- `agent/tests/it/sa195_task_tools.rs`（新）：整合測試（前綴 sa195_，isolated!() stub HOME，環境變數 OMD_TASK_LIST_ID 共享清單）。

驗收條件（本批 FR-195-01/07/09/10；AC-195-03/04/07/08，AC-195-06 compaction 與 resume 清單部分）：
- 四工具均可建立／查詢／更新狀態（pending→in_progress→completed→deleted）/列出未刪除項。
- TaskUpdate 容錯 id/task_id 與 active_form/activeForm。
- 未設 `OMD_ENABLE_TASKS=0` 時只註冊四工具，不註冊 todowrite；`requires_permission=false`，不觸發權限提示。
- id 由系統指派且單調遞增、不重複；刪除後 id 不回收。
- 清單名只接受 `[A-Za-z0-9._-]`，拒絕 `.`、`..` 與路徑分隔，不合法回錯誤不寫檔。
- 持久化原子寫入（tmp＋rename）＋鎖，損毀時回錯誤不 panic。
- module_lint 無新違規（MODULE-LINT OK 1697）；commit 4929f7aef3。
- 整合測試前綴 sa195_，已放 tests/it 並登記 main.rs。

不合併、不直接執行 gh（經 task_pr.py）、不移除 worktree。
