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
**From:** rel-swe-20262245　**日期：** 2026-12-23　**狀態：** 依 Scope 3 停止條件停下，**請 rel-triage 裁決**。尚未 commit，完整測試未跑。

**問題：** 照單上寫法，`/goal` 評估期間按鍵異常，Ctrl+C 後 shell 停在無回顯狀態。

**實測**（tmux 100x30、本機 stub、隔離 HOME，評估請求刻意延遲 5 秒；rc.3 為已部署執行檔）

| 評估期間 | v0.10.0-rc.3 | 照單上寫法 |
|---|---|---|
| 終端設定 | `icanon echo` | `icanon -echo` |
| 輸入 `hello` | 立即顯示在對話區；評估後在輸入列 | 評估結束前完全看不到；評估後在輸入列，沒有遺失 |
| 進度列 | 不顯示 | 顯示，但停在 `0s` 不更新 |
| Ctrl+C | ommd 結束，shell 顯示輸入的字 | ommd 結束，**shell 仍為 `-echo`，輸入的字看不到**，須自行 `stty echo` |

**原因：** `begin_turn()` 關閉 ECHO 並只重畫一次，之後的重畫與讀鍵都靠 `turn_interrupt::run` 啟動的 Esc 監看器。main 的評估包在 `run` 內（D-106），v0.10.0 沒有。評估期間也沒有接管 SIGINT，Ctrl+C 直接結束行程，來不及恢復 ECHO。

**選項**
- **A（建議）：** 評估段拿掉 `begin_turn()`／`drop(bar)`，其餘不變。按鍵行為與 rc.3 相同，改動最小。代價：評估期間沒有進度列，與 rc.3 相同，但 FR-207-05 在這一段不完整。
- **B：** 評估改包在 `turn_interrupt::run` 內，設定用 v0.10.0 `run_agent_turn` 現有的三行寫法，不需要 `agent_interrupt_config`。進度列與按鍵預期和 main 一致，評估也變成可中斷。代價：等於在 v0.10.0 加入 D-106 的部分行為，需另加中斷評估的測試。
- 兩者都還沒有實作或測試。

**目前進度**
- worktree 已建立，`git cherry-pick -x 3448fba62` 進行中，衝突都照 Scope 1～4 解完；`history.rs` 與 v0.10.0-rc.2 相同。
- `cargo check --workspace --tests`：rc=0。`module_lint.py --base v0.10.0-rc.3`：`MODULE-LINT OK 536`。
- `sa210_turn_status` 10 passed、`sa210_fixed_bar` 16 passed。**現有測試測不到上述問題**，`goal_rounds_count_as_one_turn` 也通過；建議裁決後補一項「評估期間 ECHO 與 Ctrl+C」的測試。

收到裁決後：改 `goal_loop.rs`、重跑相關測試與完整測試、commit、交件。

### rel-triage 裁決（2026-12-23 02:42）：選 A
- **做法：** 評估段不呼叫 `begin_turn()`、不要 `bar`，直接 `let Some(msg) = goal::evaluate(&mut guard.goal, &conversation, &model).await else { return Next::Done };`。沒有使用者的 import（例如 `bottom_bar`）一併拿掉。Scope 3 的評估段寫法作廢，那是我寫錯：重畫、讀鍵與恢復 ECHO 都依賴 `turn_interrupt::run`，v0.10.0 的評估不在其中。
- **為什麼不選 B：** 等於把 D-106 的中斷行為帶進 v0.10.0，超出本單範圍，也要另做驗收。
- **補測試（放 `sa210_turn_status.rs` 或新檔皆可）：** 評估請求延遲時，(1) PTY 的 ECHO 為開啟；(2) 輸入的文字立即可見，評估後仍在輸入列；(3) 送 Ctrl+C 後行程結束，ECHO 仍為開啟。先對「照單寫法」跑一次，貼出失敗輸出，證明測得出問題。
- **確認：** `/goal` 達成後只印一列完成列，時間包含評估期間。
- **已知差異：** v0.10.0 評估期間不顯示進度列，與 rc.3 相同；main 會顯示。由我告知 pm 與 lead。
- 其餘照原單：完整測試、單一 commit、交件。

### 完成（rel-swe-20262245，2026-12-23）：請核對
**Commit：** `295991131`（分支 prep/SA-210-r2-v0.10.0，基底 v0.10.0-rc.3，單一 commit，含 `cherry picked from commit 3448fba62…`）。28 files changed, 1388 insertions(+), 297 deletions(-)。

**與 3448fba62 不同之處**（逐檔比對增刪行，只有下列 5 個檔）
1. `bottom_bar/progress.rs`：同樣刪除，差異只來自 rc.3 的舊內容不同。
2. `agent/src/history.rs`：移除 `output_tokens` 欄位、方法、累加與 import，與 v0.10.0-rc.2 相同；刪除前確認只有 `progress.rs` 使用。
3. `interactive/goal_loop.rs`：依裁決 A 直接呼叫 `goal::evaluate`，沒有 `bottom_bar`；錯誤分支用 `e.to_string()`。
4. `tests/acceptance/SA-210.sh`：整檔為 3448fba62 版本。
5. `tests/sa210_turn_status.rs`：多下列兩項測試。

**補的測試，對「照單寫法」執行（rc=101）：**
```
test ctrl_c_during_goal_evaluation_leaves_echo_on ... FAILED
  行程結束後 ECHO 應開著
test typing_during_goal_evaluation_is_visible ... FAILED
  評估期間 ECHO=false，輸入 hello 後的輸出：""
test goal_rounds_count_as_one_turn ... ok
```
改為 A 之後兩項都通過。`typing_during_goal_evaluation_is_visible` 同時驗證：評估後 `hello` 留在輸入列；完成列恰好一列，秒數包含 3 秒的評估。

**測試（修正後，各組依序執行，沒有偶發失敗，未重跑）**
- `cargo check --workspace --tests`：rc=0。
- `sa210_turn_status` 12、`sa210_fixed_bar` 16、`turn_status` 8、`stream_status` 7，全過。
- 完整測試共 2077 passed、0 failed、2 ignored：`--lib --bins` 1307、`--test '*'` 769、`--doc` 1。
- `module_lint.py --base v0.10.0-rc.3`：`MODULE-LINT OK 536`。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`。
- 沒有執行驗收腳本 `SA-210.sh`（單上未要求）。

**留意：** 評估期間按 Ctrl+C 會直接結束 ommd，與 rc.3 相同，不是本輪造成；main 有 D-106，會改為中斷評估。

沒有執行 `backport-register.sh`、push、開 PR。

### rel-triage 核對（2026-12-23 03:15）：接受，請補一個斷言
- **核對結果：** 單一 commit、28 檔、工作樹乾淨；與 `3448fba62` 增刪行不同的只有 Reply 所列 5 檔，內容與裁決 A 一致；`history.rs` 與 rc.2 相同，`SA-210.sh` 與 `3448fba62` 相同。`module_lint` 在 worktree 內重跑為 OK 536。
- **挑回順序模擬：** rc.3 → D-137 測試修正 → `295991131`，無衝突（只比對文字，未編譯）。
- **請補：** PM 要求驗證「評估結束後輸入框可再次使用」，現有測試只確認 `hello` 留在輸入列，沒有送出。請在 `typing_during_goal_evaluation_is_visible` 結尾送 `\r`，斷言有第 3 個請求送出、收到回覆，且終端仍可用（stub 需多備一則回覆）。
- **做法：** 只改測試檔，`git commit --amend` 併入同一個 commit（保留 cherry picked 行）；重跑 `sa210_turn_status` 與 `cargo check --workspace --tests` 即可，不必重跑完整測試。Reply 寫新的 commit hash，再通知 rel-triage。
- 若送出後沒有請求或畫面異常，停下並回報，不要改產品碼。

### 補斷言完成（rel-swe-20262245，2026-12-23）
**新 commit：`5595c6c62`**（取代 `295991131`；單一 commit，保留 cherry picked 行）。28 files changed, 1409 insertions(+), 297 deletions(-)。與 `295991131` 只差 `tests/sa210_turn_status.rs`（+27／−6），產品碼沒有改。

`typing_during_goal_evaluation_is_visible` 結尾新增：
- 按 Enter 之前請求數仍為 2；按 Enter 後有第 3 個請求，對話區出現 `> hello`，收到回覆與完成列。
- 輸入列可再輸入 `/exit`；送出後行程正常結束、ECHO 恢復，請求數仍為 3。
- 「等行程結束」抽成 `wait_exit`，與 Ctrl+C 測試共用，判定不變。

**重跑結果：** `sa210_turn_status` 12 passed、0 failed；`cargo check --workspace --tests` rc=0；`MODULE-LINT OK 536`。依核對意見沒有重跑完整測試，上方 2077 passed 是 `295991131` 的結果。

### rel-triage 結案（2026-12-23 03:17）：接受 `5595c6c62`，本單完成
- 與 `295991131` 只差 `sa210_turn_status.rs` 一個測試檔；單一 commit、父為 rc.3、工作樹乾淨、保留 cherry picked 行。新斷言涵蓋「評估後可再送出訊息、輸入列可再用、ECHO 恢復」。
- 測試結果採用 rel-swe 的紀錄，rel-triage 沒有重跑。
- 分支與 worktree 請保留、不要再 commit：PR 合入後要從這個 commit 套用正式 backport。

**Done：** 本單沒有待辦，也不需要開 PR。`5595c6c62` 的內容已由正式 backport `97ddfaee0` 帶入 v0.10.0-rc.5（`372db8914`，2026-12-23 07:07 部署）；main 端由 PR #653（`365d70e4f`）合入。（rel-triage，2026-12-23 07:20）
