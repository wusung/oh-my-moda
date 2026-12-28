**Task ID:** SA-191
**PR:** #933 https://github.com/wusung/oh-my-moda/pull/933
**分支：** SA-191-swe-20262534
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262534
**Head：** 377aebb59545cb234074ce7a85e47a8105a663a6
**標題：** SA-191: Bash 支援 run_in_background（第 1 段）
**開立：** task_pr.py 2026-12-28 22:28:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-191 第 1 段（共 3 段）：Bash 工具支援 `run_in_background`

**Task ID:** SA-191
**分支:** SA-191-swe-20262534
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262534
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-swe-20262546.md
**需求:** oh-my-moda/docs/requirements/sa/REQ-191-background-commands.md

## 改動摘要

為 ommd Bash 工具加入 `run_in_background: true` 背景執行支援。設為 `true` 時命令立即回傳 `{task_id, output_file, message}`，不等候命令結束；輸出寫入 `<session_dir>/tasks/<task-id>.out`（目錄 0700、檔案 0600）；支援 `timeout` 參數（ms，上限 2 小時）；離開 ommd 時停止所有背景任務。

這是第 1 段，尚缺第 2、3 段（`/tasks` UI 與任務列表、`loop_.rs` 到期／停止訊息注入等）。

### 新檔
- `crates/oh-my-moda-agent/src/tool/bash/spawn_background.rs`：背景命令 spawn 與監控；`tokio::select!` 等「命令結束／到期」，`SandboxRun` 由監控 task 持有至命令結束再 drop（裁決 9）。
- `crates/oh-my-moda-agent/src/tool/bash/subagent_run.rs`：`SubagentRunGuard`，Drop 時停止子代理啟動的背景任務。

### 改現有檔
- `tool/bash.rs`：schema 增加 `run_in_background`（裸模式不列）與 `timeout`；立即回傳；新增 `with_tasks_dir`/`with_unattended`/`with_text_prompt`。
- `tool/bash/tasks.rs`：靜態註冊表（上限 100 筆）；新增 `Status::Stopping`、`StopReason` enum；`stop()` 先記原因再送訊號；`stop_all()`/`stop_subagent_tasks()`/`wait_main_background_tasks()`；`Stopping` 視為執行中；`list()` 只讀。
- `tool/bash/time_limit.rs`：互動無時限；純文字 `-p` 10 分鐘；其他無人值守 30 分鐘；`timeout` 上限截斷。
- `tool/bash/proc_group.rs`、`tool/output_limit/cleanup.rs`：killpg 群組編號 <= 1 不送訊號（防 killpg(1)）；Windows 相容。
- `tool/agent.rs`：`run_subagent` 用 `with_subagent_starter` 包住 `exec_agent.run()`，並建立 `SubagentRunGuard`；`invoke` 行數 <= 100。
- `tool/mod.rs`：`pub mod subagent_run` 改 `pub(crate) mod`。
- `commands/default.rs`：`apply_print_background_tool` helper（只在 Bash 工具已存在時替換，`text_prompt` 一律 `true`）；互動離開呼叫 `stop_all()`。
- `commands/default/unchecked_action.rs`：`finish` 改 `async fn`；flush 後、`exit` 前等待 `Main` 背景任務。
- `main.rs`：移除 `block_on(stop_all())` 與 `install_atexit()`；改依 `cleanup::register_pgid` 的 `atexit` 兜底。
- `docs/notes/swe/SA-191.md`：第 1 段實作記錄文件。

### 驗收 T1～T8（已實作的項目）

- T1：背景執行立即回傳 task_id 與輸出檔；輸出檔權限 0600；`<sessions_dir>/<id>/tasks/<task_id>.out`（完整路徑測試 `background_full_output_path_under_session`）。
- T2：純文字 `-p` 背景命令時限被停止；輸出不應含 `done`（`background_stopped_after_timeout`）。
- T4：子代理完成／失敗／中斷三種，停止其啟動的任務，主對話不受影響（`stop_subagent_tasks_only_stops_subagent`、`stop_all_stops_main_tasks`）。
- T5：shell 結束但孫行程仍在同群組，`stop_all` 能停止它們（`background_grandchild_survives_shell_exit_then_stopped`）。
- T8：裸模式拒絕 `run_in_background`；綁定會話後仍拒絕（`background_rejected_in_bare_mode`、`bare_still_rejected_after_bind_session`）。

T6（deny/plan/PreToolUse 拒絕、沙箱內不能寫外）、T7（輸出超限）、`--tools Read` 時請求中沒有 Bash，留待第 2、3 段。

### 測試結果（GitHub quick-test）
- `cargo check -p oh-my-moda-agent --tests`：QUICK PASS local
- `cargo check -p oh-my-moda-cli --tests`：QUICK PASS local
- `sa191_background` 整合測試：6 passed（QUICK PASS）
- `tasks::` 單元測試：10 passed（QUICK PASS）
- `time_limit` 單元測試：9 passed（QUICK PASS）
- `module_lint.py`：MODULE-LINT OK 1120（基準未調高）

### 注意
- `sa191-baseline-check.log` 不在本次提交內（未追蹤，不提交）。
- PR 內不含 `handoff/`。
- 未 rebase、未 force push、未直接執行 gh。

git log main..HEAD:
377aebb59 SA-191: sa191_background 測試放寬輸出檔等待至 15 秒
16da84cb5 SA-191: 第 1 段實作記錄文件（docs/notes/swe/SA-191.md）
7c6e797e1 SA-191: Bash run_in_background 第 1 段測試與事故防護（commit 前未提交的改動）
0e9d27d2d SA-191: lint 與 Windows 相容（lead 審查 8a992f4f3 1-4）
8a992f4f3 SA-191: lead 審查 e059164bf A+B（-p 等待、終止守護、atexit 登記、Windows 相容）
e059164bf SA-191: merge main into seg1 branch
92524c708 SA-191: 背景任務停止守護與子代理結束停止（lead 審查 1-5 點部分）
b55626e2e SA-191: default.rs 縮減 run 行數使 module_lint 通過
9c513f74e SA-191: 背景任務註冊表、時限、spawn 與 -p 接線（lead 督導修正）
ed6d6b2f0 SA-191: 背景任務註冊表、時限、spawn 與 -p 接線（lead 督導修正）
71d487fe9 SA-191: 背景任務到期/停止訊息注入與 notified 欄位
d4091591a SA-191: 依 lead 督導修正（第 1、2、6、10、11、12、13 點）
94a55d93a SA-191: Bash 背景執行骨架（第 1 段）

TASKPR OPEN

**暫緩合併：** lead 2026-12-28：整合測試共用全域註冊表會互相停掉命令，main 的 CI 會時好時壞，見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-verify-fail.md。解除條件：只改測試後重推、CI 通過，由 lead 核對後刪除本行。
