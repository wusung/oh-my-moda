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

**swe-20261937，2026-12-20：完成**

- **Commit：** `4e4ca218b`（分支 D-038-backport-v0.8.0，基底 82b21a054＝rc.7；`git cherry-pick -x -m 1 c05267d14`，訊息含 `(cherry picked from commit c05267d14ea2890c441fb5f8b280730238eaa3b5)`）。共 4 個檔，198 行新增、15 行刪除：docs/notes/swe/D-038.md、loop_.rs、loop_/tool_error.rs、tests/tool_result_is_error_structured_test.rs。
- **解衝突：**
  - loop_.rs：只加 `mod tool_error;`，依字母序放在 `mod merge_args;` 之後。未加 `mod safety_gate;`；`rg safety_gate oh-my-moda/crates/` 沒有結果。
  - scripts/module-baseline.json：用 `git checkout HEAD --` 取本線版本。
  - 沒有其他衝突。
- **核對：**
  - `git diff --stat HEAD~1 HEAD -- scripts/ .github/` 沒有輸出。
  - `git diff c05267d14 HEAD -- …/loop_/tool_error.rs …/tests/tool_result_is_error_structured_test.rs` 沒有輸出。
  - loop_.rs 與 c05267d14 之間還有差異（共 36 行：18 行新增、18 行刪除），全部來自本線未含的兩個任務：
    - **D-009**（PR #408，9aebc2967／1781df311）：`mod d009_manual_reason;`，以及 `Decision::Prompt` 分支改呼叫 `d009_manual_reason::on_prompt_permission`。
    - **SA-254**（PR #394，75cba4bcd／62b1358cc／a882b3d8e）：`mod safety_gate;` 與 bash safety_gate 拒絕段落、`ToolPermission` 加的 `#[derive(Debug)]`、denyRead／bash deny 訊息拿掉 `{shown}`、把 cwd/home/memory_dir 三行併成一行、刪除方法之間的空行（為了符合 module_lint 而壓縮）。
    - D-035（#430）、SA-196（#440）也動過 loop_.rs，但已在 rc.7（17172fdb1、63ce21e65），不造成差異。
- **驗證**（在 worktree 的 oh-my-moda/ 執行）：
  - `cargo check --workspace --tests`：通過，`Finished dev profile … in 1m 47s`，只有 warning。
  - `cargo test -p oh-my-moda-agent --test tool_result_is_error_structured_test`：`ok. 5 passed; 0 failed`。
  - `cargo test -p oh-my-moda-agent --lib loop_`：`ok. 47 passed; 0 failed; 236 filtered out`。
  - `module_lint.py`：`MODULE-LINT OK 324`。沒有超過 baseline，只有 SHRINK（例：loop_.rs 1368 → 1278）；baseline 未修改。
- **沒有做的事：** 推進器要求執行 `task_pr.py open D-038`，依本單 Scope 第 5 點沒有執行。沒有開 PR、沒有寫合併單、沒有合併 main。請 triage 執行 `backport-register.sh --seal D-038-backport-v0.8.0`。
