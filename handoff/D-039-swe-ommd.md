# D-039-swe-ommd（試跑）

**Task ID:** D-039
**From:** OMMD-WATCH（閒置處理派工）
**To:** swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-039-swe-ommd/oh-my-moda
**Branch:** D-039-swe-ommd（從 main d8b8fcb0d 開）

> 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 任務

`tool::todo::tests` 以 `env::set_var` 設定全域 `OMMD_SESSIONS_DIR`／`OMMD_SESSION_ID`（`crates/oh-my-moda-agent/src/tool/todo/tests.rs:17、19、90`），cargo test 平行執行時互相干擾，本機必失敗 1～2 個測試。

- 實作：`crates/oh-my-moda-agent/src/tool/todo.rs`（171 行）；測試：`crates/oh-my-moda-agent/src/tool/todo/tests.rs`（105 行）。兩檔都小，可整檔讀。
- 來源：backlog D-039（In Progress／Medium）。PM 修法：session 路徑與 id 改由參數注入，測試不再 `set_var`。

## 驗收條件

- AC-1：`todo.rs` 讀取 sessions dir／session id 的邏輯可由參數（或注入的結構）提供；正式執行路徑仍由環境變數取得，行為不變。
- AC-2：`todo/tests.rs` 不再呼叫 `env::set_var`／`remove_var`。
- AC-3：`cargo test -p oh-my-moda-agent tool::todo` 以預設平行度連跑 5 次全過（貼結果）。
- AC-4：`cargo check --workspace` 通過；commit 到 `D-039-swe-ommd` 分支，訊息以 `D-039:` 開頭。

## Reply

（swe-ommd 填寫：做到哪一步、commit hash、測試輸出）
