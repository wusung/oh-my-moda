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

**swe-20261946 完工（2026-12-20 10:47 CST）**

**Commit：** `6d90b8b84`（分支 D-036-backport-v0.8.0，父 82b21a054＝rc.7；`cherry-pick -x -m 1 73df8c3fc`，訊息含 `(cherry picked from commit 73df8c3fc…)` 與移植說明）。未開 PR、未跑 task_pr.py、未合 main。

**移植說明（與 73df8c3fc 的差異）：**
- 原樣帶入：`child_registry.rs`、`child_registry_stub.rs`（`git diff 73df8c3fc HEAD` 兩檔無輸出）、`Cargo.toml`（libc）、`client.rs`／`pool.rs` 的 `shutdown()`（自動合併，無 SA-267 符號）、`lib.rs`（child_registry unix／stub 兩段＋`pub use child_registry::shutdown_all;`；無 reader／events）、`tests/shutdown_test.rs`、`cli/tests/d036_mcp_shutdown.rs`、`docs/notes/swe/D-036.md`。
- `reader.rs`：`git rm`，維持 rc.7 不存在（`git ls-tree HEAD …/reader.rs` 無輸出）。
- `connection.rs`：以 rc.7 為底改寫接線，仍是同步讀寫、無背景 reader task：
  - rc.7 的 `Io { stdin, lines }` 單一 Mutex 拆成 `stdin: Mutex<Option<ChildStdin>>`（每寫一行短暫持有）與 `lines: Mutex<Lines<…>>`（`exchange()` 持有到收到回應，維持請求序列化）。理由：原本請求進行中整段持有 Io 鎖，shutdown 拿不到 stdin；拆開後 shutdown 可在請求進行中 `take()` 掉 stdin，kill 後 stdout EOF，進行中的 `exchange()` 讀到 EOF 回錯誤。
  - a. `spawn()`：`child.id()`＋`stdin_fd()`（非 unix 回 -1）→ `child_registry::register`；struct 加 `pid: Option<u32>`。
  - b. 新增 `impl Drop`：`child_registry::unregister(self.pid)`（rc.7 無 reader，不需 abort）。
  - c. `exited()` 取得結束狀態時 `unregister`。
  - d. `shutdown()`：設 closed → `forget_stdin` → take stdin → `GRACE` 內等結束，否則 `start_kill`＋`wait` → `unregister`。與 Redo 行為相同。
  - `write_line()` 改收 `&Mutex<Option<ChildStdin>>`，stdin 已關回 BrokenPipe "stdin closed by shutdown"（同 Redo）。
- `fake_mcp_server.py`：rc.7 為底，只加 linger／stubborn、`FAKE_MCP_PID_FILE`、`FAKE_MCP_SLEEP_LOG`、`FAKE_MCP_SLEEP_SECS`；無 events 模式、無 `FAKE_MCP_SUBSCRIBE_LOG`。
- **沒有測試被調整或標 `#[ignore]`**：「請求進行中 shutdown」在 rc.7 同步架構下（拆鎖後）可行。

**驗證（實跑）：**
- 核對 3 項：`git diff --stat HEAD~1 HEAD -- scripts/ .github/` 無輸出；child_registry 兩檔對 73df8c3fc diff 無輸出；`rg -n 'reader::|events::|McpEventSink' …/oh-my-moda-mcp/src` 無輸出。
- `cargo check --workspace --tests`：Finished（無 error；oh-my-moda-mcp crate 無 warning，其餘 warning 為既有）。
- `cargo test -p oh-my-moda-mcp`：shutdown_test 5 passed（含 pool_shutdown_kills_lingering_server_with_call_in_flight、…ignores_sigterm、process_exit ×2、sigterm）；stdio_client_test 12 passed；0 failed、0 ignored。
- `cargo test -p oh-my-moda-cli --test d036_mcp_shutdown`：1 passed（print_mode_exit_kills_lingering_mcp_server_with_tool_running）。
- `module_lint.py`：`MODULE-LINT OK 325`（只有 SHRINK 提示，未改 baseline）。
- 未跑 `cargo test --workspace` 全量（交接單未要求；CI 為最終判定）。

**triage（2026-12-20 10:5x）：已封存。**
- 依 lead 裁決併入 79276fb（PR #460）的 deny.toml 改動：`backport-register.sh` 不接受 `MAIN-CI-fail-cd682be20296` 這種 ID，且 oh-my-moda-mcp crate 由 D-036 引入，授權宣告本屬 D-036。triage 在本分支加 commit `c0f53ee95`（`cherry-pick -n -m 1 79276fb91` 後移除 docs/notes，只留 `oh-my-moda/deny.toml` +6 行：MIT-0 白名單、`[[licenses.clarify]] oh-my-moda-mcp = MIT`）。
- `BACKPORT OK D-036-backport-v0.8.0 c0f53ee95787`。
- plan-picks：`MERGE D-038-bp@4e4ca21` → `PICK 86b190b D-051` → `MERGE D-048-bp@49d0b23` → `MERGE D-036-bp@c0f53ee`（取代 73df8c3），picks=4。
- 拋棄式 worktree 從 rc.7 依序套用 4e4ca218b、86b190b、49d0b23dd、6d90b8b84、c0f53ee95：全部 OK；mcp/src 無 reader.rs／events.rs；deny.toml 含 oh-my-moda-mcp clarify。`git merge-tree --write-tree 49d0b23dd c0f53ee95` 無衝突。
- 注意：v0.8.0 不要再 `--include` 79276fb（內容已在本 backport，重複 cherry-pick 會變空 commit）。

**不需修：** D-036 backport 結案。
