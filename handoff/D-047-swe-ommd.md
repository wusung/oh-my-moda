# D-047 → swe-ommd（試跑）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-047-swe-ommd（分支 D-047-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 D-047-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 問題（backlog D-047）

session／task 對應邏輯沒有自動化測試：PR #307 刪掉了 `crates/oh-my-moda-agent/tests/session_task.rs`，目前 `task_from_cwd`、`task_compatible`、`validate_task_correspondence` 只出現在實作檔，沒有任何測試。**只加測試，不改實作。**

位置（本 worktree 實測）：`oh-my-moda/crates/oh-my-moda-agent/src/session_task.rs`（98 行）
- :14 `pub fn task_from_cwd(cwd: &Path) -> Option<String>`
- :45 `pub fn task_compatible(session_task: &Option<String>, cwd_task: &Option<String>) -> bool`
- :55 `pub fn validate_task_correspondence(`

## 要做

1. 讀 session_task.rs 全檔（98 行），貼出三個函式的簽名。
2. 單元測試：在 session_task.rs 檔尾只加一行 `#[cfg(test)] mod tests;`，測試內容放新檔 `oh-my-moda/crates/oh-my-moda-agent/src/session_task/tests.rs`。涵蓋：
   - `task_from_cwd`：worktree 路徑（如 `/x/oh-my-moda-wt/D-047-swe-ommd/oh-my-moda`）解析出 task；非 worktree 路徑回 None。
   - `task_compatible`：相同 task → true；不同 task → false；session task=None 的相容規則（依實作讀出的規則寫，並在測試註解說明）。
   - `validate_task_correspondence`：相符通過、不符回錯誤。
3. 整合測試（選做，時間不夠可略）：`oh-my-moda/crates/oh-my-moda-cli/tests/d047_session_task.rs`，用 `assert_cmd` 驗 `--session-id` 跨 task 以 exit 2 拒絕。可參考同目錄既有測試的 `Command::cargo_bin("ommd")` 寫法。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：Bash 逾時後 cargo 孫程序不會被終止（D-051），會佔滿全機 cargo 名額。
- 只允許 `cargo check -p oh-my-moda-agent --tests`，**最多 2 次**（不要用 timeout 包裝再試第 3 次）；逾時就直接 commit，訊息註明「未驗證」。
- 不改 session_task.rs 的任何實作行（只加 `#[cfg(test)] mod tests;` 一行）。
- 測試區塊不放實作檔；每次 Edit／Write 只寫一個檔，不要一次輸出多個檔。
- commit 前執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-047-swe-ommd/scripts/py/module_lint.py` 並貼結果（不是 cargo，可以跑）。

## AC

- AC-1：session_task.rs 的 diff 只有一行 `#[cfg(test)] mod tests;`（貼 `git diff --stat` 與該檔 diff）。
- AC-2：`session_task/tests.rs` 涵蓋三個函式（貼 `rg -n '#\[test\]|fn ' …/session_task/tests.rs` 輸出）。
- AC-3：module_lint 結果為 OK（貼輸出）。
- AC-4：commit 訊息以 `D-047:` 開頭，註明 cargo check 結果或「未驗證」，且註明「未跑 cargo test」。

## Reply

（swe-ommd 填寫：新增檔案、rg 輸出、module_lint 輸出、cargo check 結果、commit hash）
