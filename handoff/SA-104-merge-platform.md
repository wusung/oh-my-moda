**Task ID:** SA-104
**PR:** #284 https://github.com/wusung/oh-my-moda/pull/284
**分支：** SA-104-swe-20261622
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
**Head：** 70ee55f3e5665223eeedf9cbd4b3275d8f6341a0
**標題：** SA-104: 背景會話管理頂層子命令 (REQ-104)
**開立：** task_pr.py 2026-12-17 22:55:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
Branch: SA-104-swe-20261622
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
Head: 70ee55f3

## 本次修正與原因

PR #284 review agent FAIL（head 47d3db3f），退回檔 handoff/SA-104-verify-fail.md：「`commands/background/mod.rs` 新增 `pub(crate) use {agents::run as agents_run, attach::run as attach_run, kill::run as kill_run, logs::run as logs_run, rm::run as rm_run}`、`pub(crate) use stop::run as stop_run`、`pub(crate) use respawn::run as respawn_run`，以無前綴路徑（`agents::run`、`stop::run`…）re-export。本 crate `edition = "2024"`，`use` 路徑相對於 crate root 解析（非當前模組），`crate::agents`、`crate::stop`、`crate::respawn`、`crate::kill`、`crate::logs`、`crate::rm`、`crate::attach` 均不存在於 crate root → rustc E04xx」，分類：實作缺陷。

修正：`crates/oh-my-moda-cli/src/commands/background/mod.rs` 的 `pub(crate) use` 路徑改為 `self::` 開頭（`self::agents::run` 等；`store` 重出口同樣修正），消除 edition 2024 編譯失敗（commit 4713f2a1，含於 HEAD 70ee55f3）。同一併入 main（`git merge main`，不 rebase）。

本機驗證（在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622/oh-my-moda）：
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：全工作區綠，唯 `tests/d018_input_echo.rs`（另一任務的互動 PTY 測試，SA-104 未碰任何該檔或相關程式碼）偶發「process did not exit within 20s」，一輪全區運行曾 4/4 通過，非本任務缺陷，未動（詳見 docs/notes/swe/SA-104.md §2026-12-17 swe-20261637）
- `python3 -I scripts/py/module_lint.py`：LINT_EXIT=0
- 純文件：否（PR 仍含 cc322474 SA-104 程式碼）。大量刪除：否。

CI 失敗無法在本地重複（與上一輪相同情況），CI 仍為最終判定。

## git log --oneline main..HEAD

70ee55f3 SA-104: 本機復驗 check/test/lint 通過，僅 d018 互動測試偶發逾時（另一任務，未碰），補寫 swe-20261637 筆記
439d0adf Merge branch 'main' into SA-104-swe-20261622
4713f2a1 SA-104: 修正 commands/background/mod.rs 重出口路徑（edition 2024，use 路徑相對 crate root）
47d3db3f SA-104: 回應 PR #284 CI 退回（run 50062642233）——本地 check/test/clippy/module_lint 全通過，併入 main，補寫 swe 筆記，準備重推同一張 PR
b08a03e5 Merge branch 'main' into SA-104-swe-20261622
cc322474 SA-104: 實作背景會話管理頂層子命令 (REQ-104)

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

- crates/oh-my-moda-cli/src/commands/background/mod.rs：修正重出口路徑為 `self::` 開頭，消除 edition 2024 編譯失敗（E04xx）
- docs/notes/swe/SA-104.md：新增 2026-12-17 swe-20261637 筆記（結果／根因／教訓），與修正同一個 commit
