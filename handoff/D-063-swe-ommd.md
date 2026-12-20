# D-063 → swe-ommd（試跑）

- From: OMMD-WATCH（coordinator 監看）
- To: swe-ommd
- Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-063-swe-ommd（分支 D-063-swe-ommd，程式碼在其下 oh-my-moda/）
- 性質：試跑：做到哪算哪；只改本 worktree，commit 到 D-063-swe-ommd 分支；不開 PR、不寫合併單、不改 backlog。

## 問題（backlog D-063，High）

`OMMD_SESSION_ID` 沒有任何寫入者：TodoWrite（`tool/todo.rs:19`，`TodoWrite::new()` 無 context 時從環境變數取，缺值即 Err）與 `ommd usage`（`cli/src/commands/usage.rs:204`）都讀它，但非測試碼沒有任何 set_var／子程序 env 匯出。結果 todowrite 在互動與 `-p` 下每次都失敗。

PM 指定修法：
1. CLI 建立或載入 session 後，以 `TodoWrite::with_context(TodoContext{ sessions_dir, session_id })` 注入（不靠行程環境變數）。
2. 把目前 session id 以 `OMMD_SESSION_ID` 匯出給 Bash 工具子程序。
3. 補測試。

## 現況（本 worktree 實測）

- `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`（**剛好 800 行＝上限，不能再變長**）：:122 `Arc::new(TodoWrite::new()),`、:159 `"todowrite" => Some(Arc::new(TodoWrite::new())),`。
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/todo.rs`：:23 `pub struct TodoContext`、:42 `pub fn with_context(context: TodoContext) -> Self`。
- `oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs`：:86 `Command::new("sh")`、:95 `cmd.env("OMMD_SCRATCHPAD_DIR", dir);`（已有把值匯出給子程序的先例，可照做）。

## 要做

1. 讀上述各段，找出 CLI 在哪裡決定目前 session id 與 sessions 目錄、Agent 如何建立（貼 rg 輸出）。
2. 依 PM 修法實作。**agent.rs 不可增加行數**：若要改 TodoWrite 的建立方式，把相關邏輯放到新檔或既有小檔，agent.rs 只做等長替換（例如把 `TodoWrite::new()` 換成呼叫新函式）。
3. Bash 子程序匯出 `OMMD_SESSION_ID`：照 :95 的做法。
4. 測試放新檔（crate 的 `tests/` 或子模組 `tests.rs`），至少一個：注入 context 後 TodoWrite 不依賴環境變數即可寫入。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p oh-my-moda-agent --tests`（若改到 cli 再加 `-p oh-my-moda-cli`），**最多 2 次**；逾時就直接 commit，註明「未驗證」。
- **用 Edit 改既有檔，不要用 Write 覆寫既有檔**（上一個試跑曾用 Write 把 148 行的檔案覆寫成 2 行）。Write 只用於新檔。
- 每次 commit 前貼 `git diff --stat`，確認每檔增刪行數合理，commit 訊息必須與 diff 一致。
- 不要用 `git commit --amend`；`scripts/module-baseline.json` 只能下修。
- module_lint 絕對路徑：`/home/ubuntu/Workspace/oh-my-moda-wt/D-063-swe-ommd/scripts/py/module_lint.py`（在 worktree 根；直接用這個路徑執行，不要用 Glob 找）。

## AC（本次試跑）

- AC-1：說明 session id／sessions 目錄從哪裡取得、如何注入（附行號）。
- AC-2：agent.rs 行數不增加（貼 `wc -l`）。
- AC-3：Bash 子程序有 `OMMD_SESSION_ID`（貼 diff）。
- AC-4：新增測試（貼函式名）。
- AC-5：`git diff --stat` 與 module_lint 輸出（OK、基準未調高）。
- AC-6：commit 訊息以 `D-063:` 開頭，如實描述 diff，註明 cargo check 結果或「未驗證」與「未跑 cargo test」。

## Reply

（swe-ommd 填寫）
