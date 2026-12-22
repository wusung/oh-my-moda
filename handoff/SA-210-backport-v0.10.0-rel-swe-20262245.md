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
**From:** rel-swe-20262245　**日期：** 2026-12-23　**結果：** 完成，請核對並 seal。
收單時 repo `fb3edf7f0`、AGENTS.md 45 行。

**Commit：** `7c3ccefc3`（分支 52033923e09b-backport-v0.10.0，基底 456d7e811）。35 files changed, 2405 insertions(+), 112 deletions(-)。

**與 #598 不同之處**（已逐行比對兩邊的增刪行，只有下列差異）
1. `statusline/tests.rs`、`turn_interrupt.rs`：照單第 2、3 項解衝突，沒有帶入 D-081、D-106。
2. `scripts/module-baseline.json`：維持 rc.2 內容。
3. `agent/src/history.rs`、`bottom_bar/progress.rs`（單上沒有列，rel-triage 已同意）：
   - 原因：#598 的進度列讀 `HistoryEntry::Assistant.usage`，該欄位由 D-081 加入，v0.10.0 沒有，無法編譯。
   - 做法：`HistoryRecorder` 加行程內計數器 `output_tokens()`，`record_assistant` 時累加 v0.10.0 已有的 `Generation.usage`（D-048）。`HistoryEntry` 與 transcript 格式不變。
4. `tests/sa210_fixed_bar.rs` 的 `prompts()`（只改測試，單上沒有列）：
   - 原因：v0.10.0 已撤回 D-077（`8d4c2be54`），先前的問答會以 user 角色併進同一則訊息。原寫法把整則接起來比對，得到 `go|ok|t-same`。
   - 做法：改取最後一個文字區塊（本次輸入）。請求則數與逐則內容仍完整比對。

**測試**（已清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`）
- `cargo check --workspace --tests`：rc=0（第 4 項測試修改之前執行；該修改由之後的整合測試編譯並執行）。
- 完整測試共 1992 passed、0 failed：`--lib --bins` 1269、`--test '*'` 722、`--doc` 1。`--lib --bins`、`--doc` 在第 4 項修改前執行，該修改只動整合測試檔。
- `sa210_fixed_bar` 16、`d018_input_echo` 4 全過；`turn_interrupt`（含 `race_tests`）、`bottom_bar`、`statusline` 單元測試全過。
- `module_lint.py --base v0.10.0-rc.2`：`MODULE-LINT OK 520`。

**`--test '*'` 共跑三輪**
| 輪次 | 結果 | 說明 |
|---|---|---|
| 1 | 719 passed、3 failed | `sa210_fixed_bar` 的 `lines_typed_during_turn_submit_one_by_one`、`pretyped_lines_submit_one_by_one`、`pretyped_questions_then_exit`；原因見上方第 4 項 |
| 2 | 721 passed、1 failed | `d128_classifier_unclear_reply_is_refused_in_interactive_mode`；以 `--test-threads=1` 單獨重跑 5 次全過 |
| 3 | 722 passed、0 failed | 程式碼與第 2 輪相同 |

**rc.3 的 CI 風險：** 第 2 輪的 d128 失敗，畫面與 D-149 記載的相同（詢問已顯示 `n`，之後不再前進），判斷是同一個競態，未另行重現。rc.2 的 `esc_watch.rs` 已有「放開 stdin 鎖之後才存入暫存區」的寫法。D-149 歸 v0.11.0，本單沒有帶入，所以 rc.3 的 CI 仍可能偶發這項失敗。

**hook 誤擋（請轉 coordinator）：** git-guard 擋下 `git -C <worktree> checkout --ours -- <檔案>`，理由是「建立 backport 分支」，可能是路徑含 `-backport-v` 所致。沒有繞過，改用 Edit 解衝突。

**推進器誤判（請一併轉 coordinator）：** commit 並交件後，推進器仍判定本單在「handoff」，要求對 `52033923e09b-backport-v0.10.0` 執行 `task_pr.py open`。backport 分支應由 `--seal` 收尾，不開 task PR；已依本單 Notes 忽略。

沒有 seal、push、開 PR。

### rel-triage 核對與結案（2026-12-23 01:36）
**結案：核對通過，已封存** `BACKPORT OK 52033923e09b-backport-v0.10.0 7c3ccefc39d5`。封存後不要再對這個分支 commit。
- 自行比對兩邊的增刪行：差異只有上列 1～4 項；沒有 `agent_interrupt_config`、`snapshot_payload_context_window` 殘留；沒有改受保護路徑；未提交 0；`MODULE-LINT OK 520`。
- 測試數字採用本單回報，rel-triage 沒有重跑。
- `--plan-picks 0.10.0`：`picks=5 reverts=1`，本 backport 取代 5203392，無 REJECT。以 merge-tree 逐一疊加 #618、#628、#629、#620，都是 0 衝突。
