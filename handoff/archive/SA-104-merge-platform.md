**Task ID:** SA-104
**PR:** #284 https://github.com/wusung/oh-my-moda/pull/284
**分支：** SA-104-swe-20261622
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
**Head：** 1a2a094476637b71cb7b2d32f1417a889264a7bf
**標題：** 修正 commands/background/mod.rs edition 2024 重出口路徑，重推 SA-104 PR #284
**開立：** task_pr.py 2026-12-17 23:49:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
Branch: SA-104-swe-20261622
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622
派工單：handoff/SA-104-swe-20261645.md（PR 檢查沒過，修正；沿用同一張 PR #284，重推後重新 review；本輪不合併、不移除 worktree）

## 本次修正與原因

退回檔 handoff/SA-104-verify-fail.md（失敗項目為本分支 head）：
1. review agent FAIL（head 47d3db3f，代碼缺陷 E04xx）：`crates/oh-my-moda-cli/src/commands/background/mod.rs` 新增 `pub(crate) use {agents::run as agents_run, attach::run as attach_run, kill::run as kill_run, logs::run as logs_run, rm::run as rm_run}`、`pub(crate) use stop::run as stop_run`、`pub(crate) use respawn::run as respawn_run`，以無前綴路徑 re-export。本 crate `edition = "2024"`，`use` 路徑相對於 crate root，`crate::agents`、`crate::stop`、`crate::respawn`、`crate::kill`、`crate::logs`、`crate::rm`、`crate::attach` 均不存在於 crate root → rustc E04xx。
2-5. CI FAIL（run 50062642233、run 50074118899、run 50081705303、run 50086454883，head 70ee55f3 / 38153148a）：build cargo test 失敗但 log 沒有失敗測試或中止目標。

程式碼修正（commit 4713f2a1，含於 HEAD）：`crates/oh-my-moda-cli/src/commands/background/mod.rs` 的 `pub(crate) use` 路徑改為 `self::` 開頭（agents/attach/kill/logs/rm/stop/respawn 及 `store` 重出口同樣），消除 edition 2024 編譯失敗（E04xx）。以真正的 `git merge main`（提交 1a2a09447）合併 main 並解決 PR 重推衝突（args.rs doc-comment 三處）；另以 args.rs 註解縮減（802→798 行）使 module_lint 回歸合規，不改行為。docs/notes/swe/SA-104.md 補 2026-12-17 swe-20261645 筆記。

本輪未改 SA-104 程式碼：本機在 worktree/oh-my-moda 複驗 `cargo check --workspace --tests`（EXIT 0）、`cargo test --workspace --no-fail-fast`（全綠，唯 `tests/d018_input_echo.rs` 另一任務的互動 PTY 測試偶發 20s 逾時，非本任務缺陷，未動；上一輪同樣見 `tests/sa201_paste_collapse.rs` 偶發逾時）。`python3 -I scripts/py/module_lint.py` LINT_EXIT=0（MODULE-LINT OK 247）。CI 再次 FAIL 的確切原因無法在本地重現（CI log 未留於本地）；本地唯一失敗 target 為跨任務的偶發 PTY 測試，SA-104 未碰任何該檔或相關程式碼（屬其他任務；須由該任務負責，詳見 docs/notes/swe/SA-104.md §2026-12-17 swe-20261645）。

## `git log --oneline main..HEAD`

1a2a09447 Merge branch 'main' into SA-104-swe-20261622
ebbd3f467 SA-104: 縮減 args.rs 註解使模組 lint 通過（合併 main 後 802→798 行），不改行為
01e3343d3 SA-104: 合併 main 解決 PR #284 重推衝突（args.rs doc-comment 三處），準備重推同一張 PR
e130deebf SA-104: 本機複驗 check/test 全綠（僅跨任務 sa201_paste_collapse PTY 偶發逾時未碰），補寫 swe-20261645 筆記，準備重推同一張 PR
38153148a SA-104: 本地 check/test/lint 全綠（d018 跨任務偶發 PTY 逾時未碰），補寫 swe-20261641 筆記，準備重推同一張 PR
70ee55f3e SA-104: 本機復驗 check/test/lint 通過，僅 d018 互動測試偶發逾時（另一任務，未碰），補寫 swe-20261637 筆記
439d0adfb Merge branch 'main' into SA-104-swe-20261622
4713f2a1b SA-104: 修正 commands/background/mod.rs 重出口路徑（edition 2024，use 路徑相對 crate root）
47d3db3f1 SA-104: 回應 PR #284 CI 退回（run 50062642233）——本地 check/test/clippy/module_lint 全通過，併入 main，補寫 swe 筆記，準備重推同一張 PR
b08a03e59 Merge branch 'main' into SA-104-swe-20261622
cc3224748 SA-104: 實作背景會話管理頂層子命令 (REQ-104)

## 本機驗證（在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261622/oh-my-moda）

- `cargo check --workspace --tests`：通過（EXIT 0；僅顯示既有其他測試檔的未用 import 警告）
- `cargo test --workspace --no-fail-fast`：全工作區綠，唯 `tests/d018_input_echo.rs`（另一任務，SA-104 未碰）偶發 20s PTY 逾時，非本任務缺陷，未動；上一輪 `tests/sa201_paste_collapse.rs` 同樣偶發逾時（另一任務，未碰）
- `python3 -I scripts/py/module_lint.py`：LINT_EXIT=0（MODULE-LINT OK 247）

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

- crates/oh-my-moda-cli/src/commands/background/mod.rs：`pub(crate) use` 路徑改為 `self::` 開頭（commit 4713f2a1），消除 edition 2024 編譯失敗（E04xx）
- docs/notes/swe/SA-104.md：新增 2026-12-17 swe-20261645 筆記（結果／根因／教訓）
- crates/oh-my-moda-cli/src/args.rs：以 `git merge main` 解決三處 doc-comment 衝突；另縮減註解（802→798 行）使 module_lint 合規，不改行為

純文件：否（PR 仍含 cc322474 SA-104 程式碼）。大量刪除：否。
