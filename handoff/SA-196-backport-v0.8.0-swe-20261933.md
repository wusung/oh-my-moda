**Task ID:** SA-196（出版線 backport：v0.8.0-rc.7 阻斷修正）
**From:** triage（出版工作，2026-12-20；依 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.8.0-rc.7-triage.md）
**To:** swe-20261933
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-196-backport-v0.8.0（分支 SA-196-backport-v0.8.0，基底 v0.8.0-rc.6；已由 backport-register.sh 建立，不要另開）

**Background：** release.sh 出 v0.8.0-rc.7 時 cherry-pick `3bbd0781e`（Merge PR #440，SA-196 --max-turns 錯誤訊息／--help／no-progress wrap-up）有 3 個衝突（triage 已以拋棄式 worktree 模擬確認）：
1. `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` 只有一處，在 `mod` 宣告區：HEAD 只有 `mod merge_args;`；PR 端另有 `mod d009_manual_reason;`、`mod max_turns;`、`pub use max_turns::{configure_print_mode, DEFAULT_MAX_ITERATIONS_INTERACTIVE, LIMIT_PRECEDENCE};`、`use max_turns::LimitSource;`、`mod safety_gate;`。其中 `d009_manual_reason`（D-009）與 `safety_gate`（SA-254）不屬本線，rc.6 沒有這兩個檔，自動合併後的 loop_.rs 也沒有引用它們。
2. `oh-my-moda/tests/acceptance/SA-196.sh`：本線沒有這個檔（modify/delete）。
3. `scripts/module-baseline.json`。

**Scope：**
1. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-196-backport-v0.8.0 cherry-pick -x -m 1 3bbd0781e`。
2. 解衝突（每個指令單獨一行執行，git-guard 會把同一行的 `git -C` 誤判為 `checkout -C`）：
   - loop_.rs：保留 `mod merge_args;`，加入 `mod max_turns;`、`pub use max_turns::{…};`、`use max_turns::LimitSource;` 三行；**不要**加 `mod d009_manual_reason;`、`mod safety_gate;`。
   - SA-196.sh：取 PR 版本（`git -C <wt> checkout 3bbd0781e -- oh-my-moda/tests/acceptance/SA-196.sh`），它只是驗收腳本。
   - module-baseline.json：取本線（HEAD）版本，backport 不得改 `scripts/`。
   - `git add` 後 `cherry-pick --continue`。若出現其他衝突，或編譯需要 d009／safety_gate 的程式，停止並在 Reply 回報，不要自行搬入其他任務的程式。
3. 核對（貼輸出）：`git -C <wt> diff --stat HEAD~1 HEAD -- scripts/` 無輸出；`git -C <wt> diff 3bbd0781e HEAD -- oh-my-moda/crates/oh-my-moda-agent/src/loop_/max_turns.rs` 無輸出；說明 loop_.rs 與 3bbd0781e 剩餘差異來自哪些本線未含的任務。
4. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-196-backport-v0.8.0/oh-my-moda 執行 `cargo check --workspace --tests`、`cargo test -p oh-my-moda-agent max_turns`、`cargo test -p oh-my-moda-cli max_turns`（若無此過濾的測試，改跑 PR #440 新增的測試檔），以及 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-196-backport-v0.8.0/scripts/py/module_lint.py`，貼結果摘要。lint 若因本線 baseline 較舊而 FAIL，貼出項目並回報，不改 baseline。
5. 不改 `.github/`、`scripts/`；不寫合併單、不合併 main、不開 PR（main 已有 3bbd0781e）。推進器若要求 `task_pr.py open`，不要照做（backport 分支依 release.md 不開 PR）。

**完工：** commit 後在下方 Reply 寫 commit hash 與驗證摘要；triage 收到後執行 `backport-register.sh --seal SA-196-backport-v0.8.0`。

## Reply
