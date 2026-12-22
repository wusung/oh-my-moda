**Task ID:** D-137-backport-v0.9.0
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262239
**Assignee:** rel-swe-20262239
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-137-backport-v0.9.0
**分支：** D-137-backport-v0.9.0
**優先度：** High（安全；擋 v0.9.0 正式版）
**開工條件：** rel-triage 登記 backport 並通知後才開工（PR #629 合入 main 之後）。worktree 由登記腳本建立，不要自己建。
**Background:** 專案內的設定檔可以自行核准 `.mcp.json` 伺服器並執行其命令。PR #629 已在 main 修正；挑回 v0.9.0 只有 `session_load.rs` 一處衝突，因此另做 backport。
**先 Read：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-137-backport-v0.9.0-triage-rel-triage.md （triage 的解法）以及 /home/ubuntu/Workspace/oh-my-moda/handoff/D-137-swe-20262232.md （原任務）。

**Scope:** 只在上述 worktree 工作；Rust workspace 在其 `oh-my-moda/` 子目錄。
1. `git cherry-pick -x -m 1 <#629 的合併 sha>`（sha 由 rel-triage 在開工通知中提供）。
2. `commands/mcp/session_load.rs` 的 `load_scoped` 照 triage 單的程式碼解衝突：保留 v0.9.0 兩個參數的 `hide_and_log`，其餘採用 #629。
3. **不要帶入** `serverCommand` 或三個參數的 `hide_and_log`（D-094，屬 v0.10.0）。
4. `config.rs` 會自動合併，但兩條線差異大：確認 `local_store` 的可見性與 `notice` 變數正確，以編譯與測試為準。
5. 若編譯或測試還需要其他改動，保持最小，逐一寫明原因。不要順便修別的問題。

**Acceptance Criteria:**
- 專案的 `.claude/settings.json`、`.claude/settings.local.json` 內 `enabledMcpjsonServers`、`enableAllProjectMcpServers` 都不能使伺服器載入；專案內的拒絕仍有效。
- v0.9.0 的 `deniedMcpServers` 名稱與 URL 規則行為不變。
- `d137_mcp_project_approval.rs` 全部通過；`cargo test --workspace --no-fail-fast` 0 failed。
- 測試若因 v0.9.0 沒有 D-096（專案有 settings 檔時，使用者層設定可能整份失效）而失敗：寫明原因並通知 rel-triage，**不要刪除或放寬斷言**。
- 與基底 rc 比較，沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`；`python3 -I scripts/py/module_lint.py --base <基底 rc>` 為 `MODULE-LINT OK`。

**Artifact Location:** 該分支的新 commit；結果寫本單 `## Reply`。
**Steps:**
1. Bash：確認 worktree 的 HEAD 是通知中的基底 rc，且沒有未提交的改動。
2. cherry-pick、解衝突、`cargo check --workspace --tests`。
3. 先跑 `d137_mcp_project_approval` 與 `d052_mcp_session_load`，通過後跑 module_lint 與完整測試。完整測試可把 `--lib --bins`、`--test '*'`、`--doc` 分開執行，但 cargo 全機同時最多 2 個。測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。
4. 偶發失敗（例如 `sa201_paste_collapse`、`d018_input_echo`、`sa118_interrupt`）以 `--test-threads=1` 單獨重跑，兩次結果都寫出。
5. commit，Reply 寫 commit hash、diff stat、與 #629 不同之處、測試總數，然後執行：
   `herdr agent prompt wD:p2F0 "D-137-backport-v0.9.0 本線修正完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/D-137-backport-v0.9.0-rel-swe-20262239.md"`

**Notes:**
- 不要 seal、不要 push、不要開 PR（main 已有 #629）、不要跑 release.sh、不要合併 main。推進器若催你替 backport 分支開 task PR，忽略。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒、隔離 HOME。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。
- commit 訊息用專案慣例；不要用 `-c user.name`／`-c user.email`。

## Reply
