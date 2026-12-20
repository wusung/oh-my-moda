**Task ID:** D-036（出版線 backport：v0.8.0-rc.8 預先處理）
**From:** triage（出版工作，2026-12-20；lead 請求：D-036 Redo PR #456 疊 rc.7 有衝突）
**To:** swe-20261946
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-036-backport-v0.8.0（分支 D-036-backport-v0.8.0，基底 v0.8.0-rc.7＝82b21a054；已由 backport-register.sh 建立，不要另開）

**Background：** D-036 Redo（PR #456，合併 `73df8c3fc`）修正「ommd 以 `std::process::exit` 或訊號結束時 MCP 子程序沒有被收掉」。main 上的實作建在 SA-267（v0.9.0 開放線，不屬本線）之上：SA-267 把 rc.7 `connection.rs` 內的同步讀寫（`Io { stdin, stdout }` 一個 Mutex、`exchange()` 同步讀回應）改成背景 reader task＋新檔 `reader.rs`＋`events.rs`。所以 cherry-pick 會衝突：
1. `oh-my-moda/crates/oh-my-moda-mcp/src/connection.rs`（內容）
2. `oh-my-moda/crates/oh-my-moda-mcp/src/reader.rs`（rc.7 沒有這個檔，Redo 有改）
3. `oh-my-moda/crates/oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py`（SA-267 加了 events 模式）

**triage 裁決：比照 D-038／D-048 做 backport，但這張是「移植」不是逐行套用。** 修正核心 `child_registry.rs`（pid＋stdin fd 表、atexit／SIGINT／SIGTERM／SIGHUP 時 close stdin → GRACE → SIGTERM → SIGKILL → reap）與 SA-267 無關，可原樣帶入；只有 connection.rs 的接線要依 rc.7 的同步架構改寫。**不得**搬入 SA-267 的 reader.rs、events.rs、McpEventSink。

**Scope：**
1. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-036-backport-v0.8.0 cherry-pick -x -m 1 73df8c3fc`。
2. 解衝突（每個 git 指令單獨一行）：
   - `reader.rs`：保持 rc.7 狀態（不存在）：`git -C <wt> rm --cached` 或 `git rm` 該檔，確保 commit 後 `git ls-tree HEAD oh-my-moda/crates/oh-my-moda-mcp/src/reader.rs` 無輸出。
   - `connection.rs`：以 rc.7（HEAD）版為底，移植 Redo 的行為：
     a. `spawn()`：取得 `child.id()` 與 stdin fd（`stdin_fd()`，非 unix 回 -1），呼叫 `child_registry::register(pid, fd)`；struct 加 `pid: Option<u32>`。
     b. 新增（或補）`impl Drop`：`child_registry::unregister(self.pid)`。
     c. `exited()` 等到子程序結束時 `child_registry::unregister(self.pid)`。
     d. 新增 `pub(crate) async fn shutdown(&self)`：設 closed、`child_registry::forget_stdin(self.pid)`、關閉 stdin（rc.7 的 stdin 在 `Io` 內；要能在請求進行中關閉，可把 `Io.stdin` 改成 `Option<ChildStdin>` 或另外持有，自行設計，但**不得**改成 SA-267 的背景 reader 架構）、等 `GRACE` 後 kill 並 reap、unregister。若 rc.7 的同步架構下「請求進行中 shutdown」做不到而不改架構，就只保證「無進行中請求時」可行，並在 Reply 說明哪些測試因此調整或標 `#[ignore]` 及理由。
   - `lib.rs`：加 `child_registry` 模組（unix／非 unix stub 兩段）與 `pub use child_registry::shutdown_all;`，**不要**加 `mod reader;`、`mod events;`、`pub use events::…`。
   - `client.rs`、`pool.rs` 的 `shutdown()`：保留；若自動合併帶進 SA-267 的符號（subscribe、sink、events），刪掉。
   - `fake_mcp_server.py`：以 rc.7 版為底，只加 Redo 新增的 linger／stubborn 模式、`FAKE_MCP_PID_FILE`、`FAKE_MCP_SLEEP_LOG`、`FAKE_MCP_SLEEP_SECS`；不加 events 模式與 `FAKE_MCP_SUBSCRIBE_LOG`。
   - `scripts/module-baseline.json` 若衝突或有變動：`git -C <wt> checkout HEAD -- scripts/module-baseline.json`。backport 不得改 `scripts/`、`.github/`。
   - `git add` 後 `cherry-pick --continue`。
3. 核對（貼輸出）：`git -C <wt> diff --stat HEAD~1 HEAD -- scripts/ .github/` 無輸出；`git -C <wt> diff 73df8c3fc HEAD -- oh-my-moda/crates/oh-my-moda-mcp/src/child_registry.rs oh-my-moda/crates/oh-my-moda-mcp/src/child_registry_stub.rs` 無輸出；`rg -n 'reader::|events::|McpEventSink' /home/ubuntu/Workspace/oh-my-moda-wt/D-036-backport-v0.8.0/oh-my-moda/crates/oh-my-moda-mcp/src` 無輸出。
4. 在 /home/ubuntu/Workspace/oh-my-moda-wt/D-036-backport-v0.8.0/oh-my-moda 執行並貼結果摘要（cargo 同時最多 2 個）：
   - `cargo check --workspace --tests`
   - `cargo test -p oh-my-moda-mcp`（含 `--test shutdown_test`）
   - `cargo test -p oh-my-moda-cli --test d036_mcp_shutdown`
   - `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-036-backport-v0.8.0/scripts/py/module_lint.py`（不超過本線 baseline；超過就回報，不改 baseline）
5. 不改 `.github/`、`scripts/`；不寫合併單、不合併 main、不開 PR（main 已有 73df8c3fc）。推進器若要求 `task_pr.py open`，不要照做。
6. **時限：** rc.8 間隔約 12:00 到。11:40 前若仍無法完成（例：shutdown 測試需要 SA-267 架構），先在 Reply 寫目前狀態與卡點，triage 會請 PM 暫時略過 D-036 讓 rc.8 先出，本單續做進 rc.9。

**完工：** commit 後在下方 Reply 寫 commit hash、移植說明（與 73df8c3fc 的差異及原因）與驗證摘要；triage 收到後執行 `backport-register.sh --seal D-036-backport-v0.8.0`。

## Reply
