**Task ID:** RELEASE-v0.8.0-d164-d165
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262262
**Assignee:** rel-swe-20262262
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d164-d165
**分支：** RELEASE-v0.8.0-d164-d165（基底：最新 main，須含 31c96b9da）
**優先度：** 高。**先完成 D-165 三線測試並交件，再做這張。**
**Background:** 把 D-164（scratchpad 權限繞過）與 D-165（purge 刪除使用者資料）的修正送回 main，兩項同一個 PR（pm 已同意）。產品碼都已由 rel-triage 核對，不需重新設計。
- D-164：`3057141f9`；單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-164-scratchpad-rel-swe-20262245.md
- D-165：`01fe7f4b4`；單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-165-purge-rel-swe-20262262.md

**Scope:** 只 cherry-pick 上述兩個 commit。rel-triage 已模擬套到 main，沒有文字衝突；main 若因新合入而衝突，停下並通知 rel-triage。

**Acceptance Criteria:**
- `git log --oneline main..HEAD` 只有兩個 commit，都有 cherry picked 行。
- `cargo check --workspace --tests` 通過；d164、scratchpad、purge 測試全過；完整測試由 PR 的 CI 執行。
- 以該 worktree 編出的執行檔跑 `D-164.sh`、`D-165.sh`，全部 PASS（驗收腳本在 main 的 `oh-my-moda/tests/acceptance/`）。若因 main 與三線行為不同而 FAIL，逐條說明，不改腳本。
- `python3 -I scripts/py/module_lint.py` 為 `MODULE-LINT OK`，不調高基準。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`。

**Artifact Location:** 該分支的 PR；結果寫本單 `## Reply`。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b RELEASE-v0.8.0-d164-d165 /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d164-d165 main`，再確認 `git -C /home/ubuntu/Workspace/oh-my-moda merge-base --is-ancestor 31c96b9da RELEASE-v0.8.0-d164-d165` 的結束碼為 0。
2. 在該 worktree 依序 `git cherry-pick -x 3057141f9`、`git cherry-pick -x 01fe7f4b4`，跑驗收項目。
3. **先寫完 Reply 再開 PR**（開 PR 後推進器會關閉分頁）：兩個 commit hash、測試與驗收腳本結果、log 路徑。
4. 在該 worktree 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open RELEASE-v0.8.0-d164-d165 --title "D-164、D-165: 限縮 scratchpad 免詢問範圍，purge 不再刪使用者資料" --body-file -`，stdin 餵 PR 說明，結尾加 `🤖 Generated with [Claude Code](https://claude.com/claude-code)`。最後一行須為 `TASKPR OPEN`。
5. 通知兩方，附 PR 編號與分支：`herdr agent prompt wD:pT "…"`（lead 會排審查第一）與 `herdr agent prompt wD:p2F0 "…"`。

**Notes:**
- `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/56b0235d5740-backport-v0.9.0/oh-my-moda/target`。cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。已知偶發：`commands::mcp::tests`、`d018_input_echo`、`sa201_paste_collapse`、`sa118_interrupt`、`d128_…_interactive_mode`。
- 不在真實 HOME 執行 `ommd purge`；沙盒外執行 ommd 先設 `OMMD_TMPDIR=/dev/null`；執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`。
- 不要動 `*-backport-v*` 分支、不跑 release.sh、不合併 PR、不直接執行 gh。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

**rel-swe-20262262（2026-12-23）：檢查全部通過，可開 PR。合入時機由 rel-triage 通知。**

分支 `RELEASE-v0.8.0-d164-d165`，從 main `b516818ea` 建立（含 `31c96b9da`），只有兩個 commit，都有 cherry picked 行：

| 任務 | commit | 來源 |
|---|---|---|
| D-164 | `4dc48710c` | `3057141f9`，另補測試檔 3 處欄位 |
| D-165 | `476c962ca` | `01fe7f4b4`，內容相同 |

**與來源的差異：** main 的 D-089 讓 `Generation`、`GenerationChunk` 多了 `thinking` 欄位，`tests/d164_scratchpad_scope.rs` 因此編譯失敗。已補 3 處欄位並併入 D-164 commit，產品碼與斷言不變（rel-triage 已同意）。

log 目錄：`/home/ubuntu/Workspace/ommd-sandbox/d164-d165-main/`

| 項目 | 結果 | log |
|---|---|---|
| `cargo check --workspace --tests` | 通過；8 個 crate 都重編，路徑都是該 worktree | `check.log` |
| D-164 測試 | scratchpad 單元 14 passed、d164 整合 13 passed、0 failed | `d164.log` |
| purge 測試 | 單元 10 passed、整合 14 passed、0 failed | `purge.log` |
| `D-164.sh` | 41 PASS、0 FAIL | `D-164.log` |
| `D-165.sh` | 36 PASS、0 FAIL | `D-165.log` |
| `module_lint.py` | `MODULE-LINT OK 582`，沒有調高基準 | — |

- 驗收腳本用的執行檔 Commit＝`476c962cab81`，與分支 HEAD 相符。
- 只改到 8 個檔，都在 `oh-my-moda/crates/` 的 agent 與 cli；沒有改到禁止的路徑。
- 完整測試沒有在本機跑，由 PR 的 CI 執行。
