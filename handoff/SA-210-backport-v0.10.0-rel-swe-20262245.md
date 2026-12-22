**Task ID:** SA-210-backport-v0.10.0
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262245
**Assignee:** rel-swe-20262245
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/52033923e09b-backport-v0.10.0
**分支：** 52033923e09b-backport-v0.10.0
**優先度：** Highest（使用者指定 SA-210 最優先；同時擋住 v0.10.0-rc.3，內含 D-137 安全修正與 D-123）
**Background:** v0.10.0-rc.3 出版失敗：PR #598（SA-210 固定底部輸入區，合併 52033923e09bf1baea3c57c3e5db91460a40bc6b）挑回 v0.10.0 有兩個檔衝突。衝突都來自 main 上不屬於 v0.10.0 的其他任務，不是 SA-210 本身的問題。

**Scope:** 只在上述 worktree 工作（基底 v0.10.0-rc.2，456d7e811）；Rust workspace 在其 `oh-my-moda/` 子目錄。
1. `git cherry-pick -x -m 1 52033923e09bf1baea3c57c3e5db91460a40bc6b`。
2. `crates/oh-my-moda-cli/src/statusline/tests.rs`：只加入 #598 自己新增的 `default_line_shows_dir_branch_model_and_context`。衝突區塊中的 `MockModel` 與 `snapshot_payload_context_window_*` 屬 D-081，**不要帶入**。
3. `crates/oh-my-moda-cli/src/turn_interrupt.rs`：`agent_interrupt_config` 屬 D-106，v0.10.0 沒有，**不要帶入**。保留 v0.10.0 原本建立 `hooks`、`cfg` 的三行，後面接上 #598 的 `_bar`：
   ```rust
       let hooks = Hooks::new(agent.settings.as_ref().clone());
       let mut cfg = TurnInterruptConfig::for_session(session_id, watch_keyboard);
       cfg.scratchpad_dir = agent.scratchpad_dir.clone();
       // SA-210：turn 期間的固定底部區；`run` 返回（監看執行緒已結束）後才恢復 ECHO。
       let _bar = if watch_keyboard { crate::bottom_bar::begin_turn(agent.history_recorder.clone()) } else { None };
   ```
   其他檔若因此引用到 `agent_interrupt_config`，同樣改用 v0.10.0 的寫法。
4. **`scripts/module-baseline.json` 還原成 v0.10.0-rc.2 的內容**（受保護路徑，封存時會被擋）。
5. 自動合併的檔案也要檢查：兩條線差異大，以編譯與測試為準。若還需要其他改動，保持最小並逐一寫明原因；若需要帶入 D-106、D-081 或其他任務的功能才能運作，停下並通知 rel-triage。

**Acceptance Criteria:**
- `git diff v0.10.0-rc.2 HEAD` 與 `git diff 52033923e^1 52033923e` 的增刪行，只差上述 2～4 項與 Reply 逐項說明的部分。
- `sa210_fixed_bar`、`d018_input_echo`、`turn_interrupt`（含 `race_tests`）、`bottom_bar`、`statusline` 測試全部通過；`cargo test --workspace --no-fail-fast` 0 failed。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`。若 `Cargo.lock` 必須變動，停下並通知 rel-triage。
- `python3 -I scripts/py/module_lint.py --base v0.10.0-rc.2` 為 `MODULE-LINT OK`。

**Artifact Location:** 該分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認 worktree 的 HEAD 是 456d7e811，且沒有未提交的改動。
2. cherry-pick、解衝突、`cargo check --workspace --tests`。
3. 先跑上列相關測試，再跑 module_lint 與完整測試。測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。完整測試可把 `--lib --bins`、`--test '*'`、`--doc` 分開執行，但 cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
4. 目前機器負載高，偶發失敗（例如 `sa201_paste_collapse`、`d018_input_echo`、`sa118_interrupt`）以 `--test-threads=1` 單獨重跑，兩次結果都寫出；`sa210_fixed_bar` 若失敗，不可只當成偶發，要查原因。
5. commit，Reply 寫 commit hash、diff stat、與 #598 不同之處、測試總數，然後執行：
   `herdr agent prompt wD:p2F0 "SA-210 v0.10.0 backport 完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-backport-v0.10.0-rel-swe-20262245.md"`

**Notes:**
- 不要 seal、不要 push、不要開 PR（main 已有 #598）、不要跑 release.sh、不要合併 main。推進器若催你開 task PR，忽略。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒、隔離 HOME。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
