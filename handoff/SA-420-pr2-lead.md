**Task ID:** SA-420（PR 2）
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**優先度：** Medium，沒有前置，可與 PR 1 並行

# 背景項目的共用註冊、`/tasks`、`TaskStop`

## 正本

1. 設計：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-420/design.md` 的 §3（不含 3.6）、§6、§7。
2. 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-406、REQ-407。

## 步驟（每個 commit 完成後停下，等 lead 審查）

1. `jobs.rs`、`notice.rs`、`context.rs` 與單元測試，沒有呼叫端。
2. 呼叫處改用 `background::*`。背景命令的行為不可改變，既有測試的斷言不改。
3. `/tasks`。
4. `TaskStop`，登記位置與其他內建工具相同；`tool_names.rs`、`tool_matcher.rs`、`sa017_`、`d084_` 的清單都要更新。

## 必過測試

設計 §7 的 `jobs` 單元、`captured_scope`、`notice_cannot_be_forged`、`results_do_not_attach_files`、`a_subagent_cannot_stop_others`，以及 `task_stop` 中背景命令的部分；對照欄都要寫。還沒有呼叫端的項目以單元測試驗證。子代理不能停止別人的項目，錯誤訊息要與「找不到」完全相同。

## 共同要求

- 用 Edit／Write 修改 `<wt>` 內的檔案，路徑一律用絕對路徑。
- 每個 commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-config -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。只加明確檔案，訊息以 `SA-420:` 開頭。
- 測試以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test …` 在 GitHub Actions 執行，項數要大於 0；本機不跑 `cargo test`、`cargo build`。一律用隔離 HOME 與假憑證。
- 使用說明標「v0.12.0 起，尚未出版」；做法記在 `<wt>/docs/notes/swe/SA-420-background.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。開 PR 由 lead 放行。
- commit 與實際輸出寫進 Reply 之後（`###` 標題），再通知 lead。

## Reply

### Lead 追加（2027-01-01）：啟動時限的時間加法溢位

`mcp/src/era.rs:208`、`era.rs:284`、`http/era.rs:38`、`http/event_stream.rs:136` 都是 `Instant::now() + 啟動時限`，`MCP_TIMEOUT` 極大時會 panic（讀碼推定）。改法與 PR 1 的 `silence::within` 相同：用 `checked_add`，算不出來就視為沒有上限。先寫一個會失敗的測試確認。單獨一個 commit。

## Reply

### lead 稽核（2027-01-01）

未派。swe 名額已滿，空出後派。

### swe-20263003 執行結果（2027-01-02）

Step 1 完成：`jobs.rs`、`notice.rs`、`context.rs` 與單元測試，無呼叫端。修正 lead 審查 9c268f76c3 退回的 5 項：

1. **stop**：abort `JoinHandle`、最多等 2 秒、標記 `Stopped(reason)`；先寫入者有效（已完成的保留結果）。
2. **notice**：`text()` 輸出 `<result>` 與 `<usage>` 區塊（`Completed` 含 result/usage，`Failed` 含錯誤與部分輸出）。
3. **contain**：僅跳脫已知通知標籤的 `<` 為 `&lt;`，其餘字元（含 `>` 和標籤內容）原樣保留。
4. **detach_main**：設 `detached = true`（不隱藏結果於 `take_main`）；`take_for_model` 跳過 `detached` 項目。
5. **context starter**：`Captured::scope` 以 `tasks::scope_starter` 還原啟動者，子代理工作不再誤為 `Main`；`jobs::start` 以 `scope_starter` 包住 future 並 `clone` starter 進 `Job`。

Commit：
- `b89b2e2d9f` SA-420: 背景項目共用註冊（jobs/notice/context），修正 lead 審查 5 項
- `3ea4060b21` SA-420: 修正背景測試兩處（Captured::scope 還原 starter、contain 僅跳脫 <）

驗證：
- `cargo check -p oh-my-moda-agent --tests`：無錯誤
- `quick_test.py test oh-my-moda-agent --lib background::`：QUICK PASS，36 passed，0 failed
- `module_lint.py`：MODULE-LINT OK

停下等審查，不執行 `task_pr.py`。
