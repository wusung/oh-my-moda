**Task ID:** SA-210-r2-prep-v0.10.0
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262245
**Assignee:** rel-swe-20262245
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-r2-prep-v0.10.0
**分支：** prep/SA-210-r2-v0.10.0
**優先度：** 高（使用者指定 SA-210 最優先；lead 等本單備妥才開 main 的 PR）
**Background:** SA-210 下一輪（進度列、完成列改為 Claude Code 格式，啟動不再列建議）在 main 的 commit 是 `3448fba62`，尚未開 PR。它挑回 v0.10.0 有 3 處衝突，所以先在 rc.3 上備好解法；PR 合入 main 後，rel-triage 再登記正式的 backport 分支並套用本單的 commit。
上層單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-r2-backport-v0.10.0-rel-triage.md

**Scope:** 只在上述 worktree 工作，基底 `v0.10.0-rc.3`（210630c58）；Rust workspace 在其 `oh-my-moda/` 子目錄。
1. `oh-my-moda/crates/oh-my-moda-cli/src/bottom_bar/progress.rs`：取刪除。
2. `oh-my-moda/crates/oh-my-moda-agent/src/history.rs`：移除 rc.3 backport 才加的 `HistoryRecorder` 欄位 `output_tokens`、方法 `output_tokens()`、`record_assistant` 內的累加與相關 import。先用 `rg` 確認沒有其他使用者；目標是這個檔回到 `v0.10.0-rc.2` 的內容。
3. `oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs`：採用本輪的 `Next`、`turn_status::begin()`、`turn_status::complete()`，但保留 v0.10.0 的評估與錯誤處理：
   - import 為 `use oh_my_moda_cli::{bottom_bar, render, turn_status};` 與 `use oh_my_moda_cli::turn_interrupt::{self, TurnInterrupted};`（不需要 `TurnOutcome`）。
   - 錯誤分支：`match after_error(agent, &prompt, &e.to_string())`，`Some(p)` → `Next::Continue(p)`、`None` → `Next::Stopped`。不要用 `retry::original_message`（D-106）。
   - 評估段：
     ```rust
         let model = guard.model.clone();
         let bar = if render::interactive() { bottom_bar::begin_turn() } else { None }; // 評估期間進度列保留
         let msg = goal::evaluate(&mut guard.goal, &conversation, &model).await;
         drop(bar);
         let Some(msg) = msg else { return Next::Done };
     ```
     不要帶入 `agent_interrupt_config`（D-106）；評估期間仍不可中斷，與 rc.3 相同。若 `begin_turn()` 啟動的底部區會改變 ECHO 或 Esc 行為，導致評估期間按鍵異常，停下並通知 rel-triage。
4. `oh-my-moda/tests/acceptance/SA-210.sh`：整檔採用 `3448fba62` 的版本。
5. 自動合併的檔案以編譯與測試為準。需要其他改動時保持最小並逐項寫明；若需要帶入 D-077、D-081、D-106、SA-305 才能運作，停下並通知 rel-triage。

**Acceptance Criteria:**
- 單一 commit，含 `(cherry picked from commit 3448fba62…)`。
- 與 `git diff 3448fba62^ 3448fba62` 的增刪行差異，只有 Scope 1～4 與 Reply 逐項說明的部分。
- `cargo check --workspace --tests` 通過；`sa210_turn_status`、`sa210_fixed_bar`、`turn_status`、`stream_status` 測試全過；完整測試 0 failed。
- `python3 -I scripts/py/module_lint.py --base v0.10.0-rc.3` 為 `MODULE-LINT OK`。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`。

**Artifact Location:** 該分支的 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b prep/SA-210-r2-v0.10.0 /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-r2-prep-v0.10.0 v0.10.0-rc.3`。被 hook 擋下就回報，不要繞過。
2. `git cherry-pick -x 3448fba62`，依 Scope 解衝突，`cargo check --workspace --tests`。
3. 先跑相關測試與 module_lint，再跑完整測試（`--lib --bins`、`--test '*'`、`--doc` 可分開）。
4. commit。Reply 寫 commit hash、diff stat、與 3448fba62 不同之處、測試總數與偶發重跑結果。
5. `herdr agent prompt wD:p2F0 "SA-210 下一輪 v0.10.0 backport 已備妥，請核對：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-r2-prep-v0.10.0-rel-swe-20262245.md"`

**Notes:**
- 磁碟只剩約 64G：設 `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/52033923e09b-backport-v0.10.0/oh-my-moda/target` 重用編譯產物，不要另建 target。不要改那個 worktree 的原始碼。
- 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。qa 正在做計時類驗收，不要同時跑多個測試程序。
- 已知偶發：`d128_classifier_unclear_reply_is_refused_in_interactive_mode`（D-149）、`d018_input_echo`、`sa201_paste_collapse`、`sa118_interrupt`；失敗時以 `--test-threads=1` 單獨重跑，兩次結果都寫出。`sa210_*` 失敗要查原因，不可只當成偶發。
- 不要執行 `backport-register.sh`、不要 push、不要開 PR、不要跑 release.sh、不要合併 main。推進器若催你開 task PR，忽略。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒、隔離 HOME。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
