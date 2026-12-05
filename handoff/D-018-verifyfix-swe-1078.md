# D-018 修正交接單（批次 BATCH-20261205-2156 verify-fail）

**Task ID:** D-018（修正輪；原 swe-1079 已轉派 SA-184，由你接手）
**From:** lead（wD:pT）→ **To:** swe-1078（wD:pD5）
**分支:** `D-018-echo-fix`（保留原分支，不得新建）**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/D-018-echo-fix`（git 根；程式碼在 `oh-my-moda/` 子目錄；cwd 請先 `cd` 過去）
**verify-fail 原文:** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-018-verify-fail.md`（先完整 Read）

## 背景

批次 BATCH-20261205-2156：`cargo test --workspace --no-fail-fast`（`env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL`）：
- `sa154_interactive_rendering` 2 failed／5 passed（`ac154_01_pretyped_line_echoed_once_and_answered` 與 `ac154_03_block_structure_and_exactly_once`，isolation 重跑 3/3 皆紅，確定性失敗，0.06s）。
- `d018_input_echo`：4 passed。
- 失敗斷言點：`text.contains("\n\nassistant\n")`——kernel echo 下輸出只剩 `> \nassistant`，**assistant 標記前的空白行消失**。

## Lead 裁示（不得自行變更規格）

**FR-154-01（assistant 區塊前的空白行 = 區塊分隔）仍為有效規格。D-018 不得以「接受新格式」為由刪改測試斷言。** 採 verify-fail 建議第 1 案：恢復區塊前的空白行。第 2 案（改斷言迎合輸出）需先經 PM/SA 改 REQ-154，本輪不適用。

## 修正方向（dev 裁量實作方式）

- 在「使用者提交後、assistant 標記印出前」補印一個 `\n`（僅互動 TTY 路徑；`--print`／非 TTY／stdout 非 TTY 路徑不得多印）。
- 參考既有閘：`replay_user_messages` 的 `!interactive()` 判斷、`render.rs` 的 `interactive()`、stderr/stdout 分流（用於 permission prompt 的既有模式）。
- 注意 D-018 原意：不再手動補回顯、不重印使用者輸入；本修正只補「assistant 區塊前的分隔空行」，不是回退 echo 修正。

## 步驟

1. `cd /home/ubuntu/Workspace/oh-my-moda-wt/D-018-echo-fix/oh-my-moda`；Read verify-fail 原文。
2. Read `crates/oh-my-moda-cli/src/main.rs`、`crates/oh-my-moda-cli/src/render.rs`、`crates/oh-my-moda-cli/tests/sa154_interactive_rendering.rs`（失敗測試附近）找到 assistant 標記印出點。
3. 實施修正（只改恢復空白行所需；不動 echo 邏輯、不動其他測試的語意）。
4. `cargo check --workspace` → exit 0。**不要跑 `cargo test`**（platform 重跑）；可跑 `cargo check --all-targets`。
5. commit（只加本任務檔案，禁止 `git add -A`／`git add .`）：訊息 `D-018: restore blank line before assistant block (FR-154-01)`，必須含 Task ID。
6. **更新** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-018-merge-platform.md`（保留原 Task ID 與驗收條件）：新增「修正輪（batch 2156 verify-fail）」一節——verify-fail 檔案連結、失敗測試、修正內容、新 commit hash、`git log --oneline develop..HEAD`、check 最後 5 行真實輸出。不另建新交接單檔名（推進器以本檔重收）。
7. 回覆：commit hash、改了哪些檔、check 結果、合併單已更新。不要通知 platform（推進器會收）。

## 禁止

- 不改測試斷言去遷就輸出（AC-154 系列）。
- 不碰 `.claude/`、不改測試以外的行為；不碰 SA-184／其他分支；不 push；不動 develop。
- 不代刪 `D-018-echo-fix` 分支／worktree（保留給 platform 與後續輪次）。

## 驗收（platform 重跑）

- `env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL cargo test -p oh-my-moda-cli --test sa154_interactive_rendering` → 7 passed。
- `cargo test --workspace --no-fail-fast` 其餘全綠；`d018_input_echo` 4 passed 維持。
