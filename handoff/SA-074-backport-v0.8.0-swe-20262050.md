**Task ID:** SA-074（出版線 backport：解 v0.8.0-rc.15 出版阻斷）
**From:** triage（出版工作，2026-12-20；/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.8.0-rc.15-triage.md）
**To:** swe-20262050
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-backport-v0.8.0（分支 SA-074-backport-v0.8.0，基底 v0.8.0-rc.14＝6ea70c357；已由 backport-register.sh 建立，不要另開）

**Background：** SA-074 Redo（PR #519，合併 `ae3598477`）修 `--run --print "<p>"` 初始 prompt 未送模型（AC-016-01）與互動提示列 Ctrl+C（FR-016-03，新檔 `prompt_sigint.rs`）。release.sh 挑進 v0.8.0 時衝突：
1. `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`：`read_stdin_units` 開頭。main 版多一行 `let _leave = oh_my_moda_cli::statusline::LeavePromptOnDrop;`（REQ-076，v0.8.0 沒有這個型別）。
2. `scripts/module-baseline.json`：取本線版本。

triage 已在拋棄式 worktree 模擬：照下面的方式解衝突後，MODULE-LINT FAIL 1，原因是 `main.rs` 從 248 行變成 249 行（PR 在 main.rs 加了 `mod prompt_sigint;`），超過本線 baseline 248。backport 不得改 baseline，所以 `prompt_sigint` 的模組宣告不能放在 main.rs。

**Scope：**（每個 git 指令單獨一行）
1. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-backport-v0.8.0 cherry-pick -x -m 1 ae3598477`
2. 解衝突：
   - `interactive.rs`：刪掉衝突標記與 `let _leave = …LeavePromptOnDrop…` 那一行，保留 SA-074 的註解行（`// SA-074 / REQ-016 AC-016-01：初始 prompt…一律送出，不只回顯。`）與其後的程式碼。
   - `scripts/module-baseline.json`：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-backport-v0.8.0 restore --source=HEAD --staged --worktree -- scripts/module-baseline.json`（不要用 `checkout HEAD --`，hook 會擋）。
3. 讓 main.rs 維持 248 行：把 `mod prompt_sigint;` 從 main.rs 移除，改成 interactive 的子模組。檔案搬到 `src/interactive/prompt_sigint.rs`（以及 `src/interactive/prompt_sigint/tests.rs`），在 interactive.rs 宣告 `mod prompt_sigint;`，呼叫端 `crate::prompt_sigint::PromptSigint` 改為 `prompt_sigint::PromptSigint`。若有其他呼叫端，一併調整。`prompt_sigint.rs` 的內容不改。
4. `git add` 後 `git -C <wt> cherry-pick --continue`；步驟 3 的改動可以併在同一個 commit，或另起一個 commit，commit 訊息都要含 SA-074。
5. 核對（貼輸出）：
   - `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-backport-v0.8.0 diff --stat v0.8.0-rc.14 HEAD -- scripts/ .github/` 無輸出
   - `wc -l /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-backport-v0.8.0/oh-my-moda/crates/oh-my-moda-cli/src/main.rs` ≤ 248
   - `rg -n 'LeavePromptOnDrop' /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-backport-v0.8.0/oh-my-moda/crates` 無輸出
6. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-backport-v0.8.0/oh-my-moda 執行並貼結果摘要（cargo 同時最多 2 個）：
   - `cargo check --workspace --tests`
   - `cargo test -p oh-my-moda-cli --test sa074_run_loop`
   - `cargo test -p oh-my-moda-cli`（若 sa074 以外有失敗，貼名稱與錯誤；D-064 起未設模型不送請求，新測試若缺 `OMMD_MODEL` 就補 `.env("OMMD_MODEL","moda")`，並在 Reply 註明）
   - `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-backport-v0.8.0/scripts/py/module_lint.py` 必須 OK（不改 baseline）
7. 不改 `.github/`、`scripts/`；不寫合併單、不合併 main、不開 PR（main 已有 ae3598477）。推進器若要求 `task_pr.py open`，不要照做。

**完工：** 在下方 Reply 寫 commit hash、與 ae3598477 的差異（模組位置、刪掉的 LeavePromptOnDrop、補的測試設定）與驗證摘要；triage 收到後執行 `backport-register.sh --seal SA-074-backport-v0.8.0`。

## Reply

**狀態：** 完成（swe-20262050，2026-12-20）。Received 時主 tree `5814e7a8f`、AGENTS.md 45 行。
**Commit：** `21dfa2486`（分支 SA-074-backport-v0.8.0，父 6ea70c357＝v0.8.0-rc.14；單一 commit，含 `(cherry picked from commit ae3598477)`）。未開 PR、未合併、未寫合併單。

**與 ae3598477 的差異：**
- 模組位置：`prompt_sigint` 由 `src/prompt_sigint.rs`（main.rs `mod prompt_sigint;`）改為 interactive 子模組 `src/interactive/prompt_sigint.rs`＋`src/interactive/prompt_sigint/tests.rs`（git mv，內容不變）；`interactive.rs` 第 14 行宣告 `mod prompt_sigint;`；呼叫端 2 處 `crate::prompt_sigint::` → `prompt_sigint::`（`PromptSigint::install`、`reset()`），無其他呼叫端。main.rs 不變（248 行）。
- `interactive.rs` `read_stdin_units` 衝突：刪除 `let _leave = oh_my_moda_cli::statusline::LeavePromptOnDrop;`，保留 SA-074 註解與其後程式碼。interactive.rs 792 行（≤800）。
- `scripts/module-baseline.json`：`git restore --source=HEAD` 取本線版本。
- 測試設定：未補。`tests/sa074_run_loop.rs` 已帶 `OMMD_MODEL=mock`（第 79 行）。

**核對：**
- `git diff --stat v0.8.0-rc.14 HEAD -- scripts/ .github/`：無輸出
- `wc -l main.rs`：248
- `rg -n 'LeavePromptOnDrop' oh-my-moda/crates`：無輸出（rc=1）
- `module_lint.py`：`MODULE-LINT OK 343`（baseline 未改）

**驗證：**
- `cargo check --workspace --tests`：Finished（僅 warning）
- `cargo test -p oh-my-moda-cli --test sa074_run_loop`：2 passed; 0 failed（ac016_01、fr016_03）
- `cargo test -p oh-my-moda-cli --no-fail-fast`：567 passed、3 failed，3 項皆與本改動無關，單獨重跑全部通過：
  - `commands::mcp::tests::unapproved_server_shows_pending_approval`：`讀取目前目錄失敗: NotFound`（平行測試 cwd 競態）；單獨重跑 1 passed
  - `d018_backspace_edits_line`、`d018_echo_restored_after_session_exit`：本機 litellm 端點回 `HTTP 400 No connected db`／PTY 提示逾時；`--test d018_input_echo` 重跑 4 passed
- 請 triage 執行 `backport-register.sh --seal SA-074-backport-v0.8.0`。

**triage 封存（2026-12-20）：** 核對 21dfa2486（父 6ea70c357＝v0.8.0-rc.14）、worktree 乾淨、scripts/.github 無變動、main.rs 248 行 → `backport-register.sh --seal SA-074-backport-v0.8.0` → `BACKPORT OK SA-074-backport-v0.8.0 21dfa24865b3`；`release.sh --plan-picks 0.8.0` → `MERGE SA-074-backport-v0.8.0@21dfa24 SA-074｜backport，取代 ae35984`，picks=1。
