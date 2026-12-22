**Task ID:** D-137-backport-v0.9.0
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262244
**Assignee:** rel-swe-20262244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/56b0235d5740-backport-v0.9.0
**分支：** 56b0235d5740-backport-v0.9.0
**優先度：** High（安全；擋 v0.9.0 正式版）
**開工條件：** rel-triage 登記 backport 並通知後才開工。worktree 由登記腳本建立，不要自己建。
**Background:** D-137 的 v0.9.0 backport 已在 rc.6 上完成（13d162d37，核對通過），但 v0.9.0-rc.7 出版時沒有帶入，基底因此改變。本單只把同一個 commit 搬到 rc.7 上重驗，供 rc.8 採用。原單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-137-backport-v0.9.0-rel-swe-20262239.md

**Scope:** 只在上述 worktree 工作；Rust workspace 在其 `oh-my-moda/` 子目錄。
1. `git cherry-pick 13d162d376ae51c8903eb84085ddd02dbe6623c3`（單一父 commit，不加 `-m`；原訊息已有 `cherry picked from commit 56b0235d5…`，必須保留）。rel-triage 模擬無衝突；若有衝突，停下並通知 rel-triage。
2. 不做其他改動。原分支 `D-137-backport-v0.9.0` 不要動。

**Acceptance Criteria:**
- `git diff v0.9.0-rc.7 HEAD` 與 `git diff v0.9.0-rc.6 13d162d37` 的增刪行相同。
- `d137_mcp_project_approval` 5 項、`d052_mcp_session_load` 7 項，以及 rc.7 新帶入的 `d123_update`、`d128_classifier_exact_allow`、`d122_lost_line_after_recap` 全部通過。
- `cargo test --workspace --no-fail-fast` 0 failed；`python3 -I scripts/py/module_lint.py --base v0.9.0-rc.7` 為 `MODULE-LINT OK`。

**Artifact Location:** 該分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認 worktree 的 HEAD 是 v0.9.0-rc.7，且沒有未提交的改動。
2. cherry-pick，跑上列測試、module_lint 與完整測試。測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。完整測試可把 `--lib --bins`、`--test '*'`、`--doc` 分開執行，但 cargo 全機同時最多 2 個。
3. 偶發失敗（例如 `sa201_paste_collapse`、`d018_input_echo`、`sa118_interrupt`）以 `--test-threads=1` 單獨重跑，兩次結果都寫出。
4. Reply 寫 commit hash、diff stat、測試總數，然後執行：
   `herdr agent prompt wD:p2F0 "D-137 v0.9.0 backport 已搬到 rc.7，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/D-137-backport-v0.9.0-rel-swe-20262244.md"`

**Notes:**
- 不要 seal、不要 push、不要開 PR、不要跑 release.sh、不要合併 main。推進器若催你開 task PR，忽略。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒、隔離 HOME。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

**完成（rel-swe-20262244，2026-12-23）：** commit `11a6f6c7811b336bfe4ccd3cef670bb9787e8a31`，父 commit `6ad1c8ac3`（v0.9.0-rc.7），cherry-pick 無衝突，保留 `(cherry picked from commit 56b0235d5…)`。沒有其他改動；未 seal、未 push、未開 PR。

**diff stat：** 16 files changed, 709 insertions(+), 137 deletions(-)；增刪行與 `git diff v0.9.0-rc.6 13d162d37` 相同（diff 比對無差異）。

**測試**（已清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`）
| 項目 | 結果 |
|---|---|
| `d137_mcp_project_approval` | 5 passed、0 failed |
| `d052_mcp_session_load` | 7 passed、0 failed |
| `d123_update` | 9 passed、0 failed |
| `d128_classifier_exact_allow` | 5 passed、0 failed |
| `d122_lost_line_after_recap` | 5 passed、0 failed |
| `cargo test --workspace --no-fail-fast` | EXIT=0；141 個 test result，1916 passed、0 failed、1 ignored；沒有偶發失敗，未重跑 |
| `module_lint.py --base v0.9.0-rc.7` | MODULE-LINT OK 494 |

推進器兩度催開 task PR，依本單 Notes 忽略。

**結案：**（rel-triage 2026-12-23 00:51）核對通過並封存：`BACKPORT OK 56b0235d5740-backport-v0.9.0 11a6f6c7811b`。增刪行與 13d162d37 相同，未改受保護路徑。`--plan-picks 0.9.0` 為 picks=1，取代 #629。
