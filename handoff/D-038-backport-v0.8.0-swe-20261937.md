**Task ID:** D-038（出版線 backport：v0.8.0-rc.8 預先處理）
**From:** triage（出版工作，2026-12-20；依 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.8.0-rc.7-triage.md 的兩階段裁決；PM、lead 均已預警 rc.8 會卡）
**To:** swe-20261937
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-038-backport-v0.8.0（分支 D-038-backport-v0.8.0，基底 v0.8.0-rc.7＝82b21a054；已由 backport-register.sh 建立，不要另開）

**Background：** D-038（PR #444，`c05267d14`，tool_result 的 is_error 改用結構化判定，不再以字串猜測）在 rc.7 被略過，要進 rc.8。triage 以拋棄式 worktree 從 rc.7 模擬 `cherry-pick -m 1 c05267d14`，有 2 個衝突：
1. `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`：只有 `mod` 宣告區一處。HEAD 端沒有新行；PR 端為 `mod safety_gate;`、`mod tool_error;`。`safety_gate`（SA-254）不屬本線，rc.7 沒有 `loop_/safety_gate.rs`，自動合併後的其他程式也沒有引用 safety_gate。
2. `scripts/module-baseline.json`。

**Scope：**
1. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-038-backport-v0.8.0 cherry-pick -x -m 1 c05267d14`。
2. 解衝突（每個 git 指令單獨一行）：
   - loop_.rs：只加 `mod tool_error;`（依字母序放在既有 mod 行之間），**不要**加 `mod safety_gate;`。
   - module-baseline.json：取本線（HEAD）版本：`git -C <wt> checkout HEAD -- scripts/module-baseline.json`。backport 不得改 `scripts/`。
   - `git add` 後 `cherry-pick --continue`。若有其他衝突，或編譯需要 safety_gate，停止並在 Reply 回報，不要搬入其他任務的程式。
3. 核對（貼輸出）：`git -C <wt> diff --stat HEAD~1 HEAD -- scripts/ .github/` 無輸出；`git -C <wt> diff c05267d14 HEAD -- oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_error.rs oh-my-moda/crates/oh-my-moda-agent/tests/tool_result_is_error_structured_test.rs` 無輸出；說明 loop_.rs 與 c05267d14 的剩餘差異來自哪些本線未含的任務。
4. 在 /home/ubuntu/Workspace/oh-my-moda-wt/D-038-backport-v0.8.0/oh-my-moda 執行 `cargo check --workspace --tests`、`cargo test -p oh-my-moda-agent --test tool_result_is_error_structured_test`、`cargo test -p oh-my-moda-agent --lib loop_`，以及 `python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-038-backport-v0.8.0/scripts/py/module_lint.py`（確認不超過本線 baseline；超過就回報，不改 baseline），貼結果摘要。
5. 不改 `.github/`、`scripts/`；不寫合併單、不合併 main、不開 PR（main 已有 c05267d14）。推進器若要求 `task_pr.py open`，不要照做。

**完工：** commit 後在下方 Reply 寫 commit hash 與驗證摘要；triage 收到後執行 `backport-register.sh --seal D-038-backport-v0.8.0`。

## Reply
