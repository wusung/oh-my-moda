**Task ID:** SA-104
**PR:** #284 https://github.com/wusung/oh-my-moda/pull/284
**分支：** SA-104-swe-20261622
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
**Head：** 38153148a4a8ad242406ab92e5ee251ddb86df7a
**標題：** 修正 commands/background/mod.rs edition 2024 重出口路徑，重推 SA-104 PR #284
**開立：** task_pr.py 2026-12-17 23:17:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
Branch: SA-104-swe-20261622
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
派工單：handoff/SA-104-swe-20261641.md（PR 檢查沒過，修正；沿用同一張 PR #284，重推後重新 review；本輪不合併、不移除 worktree）

## 本次修正與原因

退回檔 handoff/SA-104-verify-fail.md（共 4 項失敗，head 均為本分支）：
1. review agent FAIL（head 47d3db3f）：`crates/oh-my-moda-cli/src/commands/background/mod.rs` 新增 `pub(crate) use {agents::run as agents_run, attach::run as attach_run, kill::run as kill_run, logs::run as logs_run, rm::run as rm_run}`、`pub(crate) use stop::run as stop_run`、`pub(crate) use respawn::run as respawn_run`，以無前綴路徑 re-export。本 crate `edition = "2024"`，`use` 路徑相對於 crate root，`crate::agents`、`crate::stop`、`crate::respawn`、`crate::kill`、`crate::logs`、`crate::rm`、`crate::attach` 均不存在於 crate root → rustc E04xx。
2. CI FAIL（run 50062642233、run 50074118899、run 50081705303）：build cargo test 失敗但 log 沒有失敗測試或中止目標。

程式碼修正（commit 4713f2a1，含於 HEAD 70ee55f3）：`crates/oh-my-moda-cli/src/commands/background/mod.rs` 的 `pub(crate) use` 路徑改為 `self::` 開頭（agents/attach/kill/logs/rm/stop/respawn 及 `store` 重出口同樣），消除 edition 2024 編譯失敗；docs/notes/swe/SA-104.md 補 2026-12-17 swe-20261641 筆記（與修正同一個 commit）。

本輪未改 SA-104 程式碼：本機在 worktree/oh-my-moda 複驗 `cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast`、`python3 -I scripts/py/module_lint.py` 均通過（結果見下）。CI 再次 FAIL 的確切原因無法在本地重現（CI log 未留於本地）；本地唯一失敗 target 為 `tests/d018_input_echo.rs`（另一任務的互動 PTY 測試，SA-104 未碰任何該檔或相關程式碼），2/2 失敗皆為「process did not exit within 20s」PTY 偶發逾時，非本任務缺陷，未動（屬其他任務；須由該任務負責，詳見 docs/notes/swe/SA-104.md §2026-12-17 swe-20261641）。

## `git log --oneline main..HEAD`

70ee55f3 SA-104: 本機復驗 check/test/lint 通過，僅 d018 互動測試偶發逾時（另一任務，未碰），補寫 swe-20261637 筆記
439d0adf Merge branch 'main' into SA-104-swe-20261622
4713f2a1 SA-104: 修正 commands/background/mod.rs 重出口路徑（edition 2024，use 路徑相對 crate root）
47d3db3f SA-104: 回應 PR #284 CI 退回（run 50062642233）——本地 check/test/clippy/module_lint 全通過，併入 main，補寫 swe 筆記，準備重推同一張 PR
b08a03e5 Merge branch 'main' into SA-104-swe-20261622
cc322474 SA-104: 實作背景會話管理頂層子命令 (REQ-104)

## 本機驗證（在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622/oh-my-moda）

- `cargo check --workspace --tests`：通過（EXIT 0；僅顯示既有其他測試檔的未用 import 警告）
- `cargo test --workspace --no-fail-fast`：全工作區綠，唯 `tests/d018_input_echo.rs`（另一任務，SA-104 未碰）偶發 20s PTY 逾時（2 失敗，非本任務缺陷，未動）；`tests/sa201_paste_collapse` 此輪通過（另一任務，偶發）
- `python3 -I scripts/py/module_lint.py`：LINT_EXIT=0（MODULE-LINT OK 243）

## 驗收條件（與原 PR 一致，不變）

- AC-104-01：`ommd agents` 列出所有背景會話（id/name/status/created/cwd）
- AC-104-02：`ommd attach <existing-session-id>` 附加並設定 running
- AC-104-03：`ommd logs <session-id>` 顯示該會話日誌摘要
- AC-104-04：`ommd stop <session-id>` 停止並回「Stopped session <id>」
- AC-104-05：`ommd rm <session-id>` 移除並回「Removed session <id>」
- AC-104-06：`ommd respawn` / `ommd respawn <session-id>` 重新生成（省略 id 取最新）
- NFR-104-02：不存在的 id/name 回明確錯誤並非零結束
- NFR-104-03：會話以 `~/.moda/background-sessions`（或 OMMD_BACKGROUND_SESSIONS_DIR）隔離

## 改了哪些檔與原因

- crates/oh-my-moda-cli/src/commands/background/mod.rs：`pub(crate) use` 路徑改為 `self::` 開頭（commit 4713f2a1，含於 HEAD 70ee55f3），消除 edition 2024 編譯失敗（E04xx）
- docs/notes/swe/SA-104.md：新增 2026-12-17 swe-20261641 筆記（結果／根因／教訓），與修正同一個 commit（commit 38153148）

純文件：否（PR 仍含 cc322474 SA-104 程式碼）。大量刪除：否。
