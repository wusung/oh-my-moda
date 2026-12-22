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

**完成（rel-swe-20262239，2026-12-23）：** commit `13d162d376ae51c8903eb84085ddd02dbe6623c3`，父 commit `9c7161a87`（v0.9.0-rc.6），保留 `(cherry picked from commit 56b0235d5…)`。未 seal、未 push、未開 PR。

**diff stat：** 16 files changed, 709 insertions(+), 137 deletions(-)

**與 #629 不同之處**
- `session_load.rs`：照 triage 單解衝突，保留兩個參數的 `hide_and_log`；`serverCommand` 未帶入。
- `tests/d137_mcp_project_approval.rs`：適配 2 處，斷言未動（rel-triage 已接受）。
  1. `Sandbox::new` 補寫內容為 `{}` 的 `managed.json`。v0.9.0 沒有 D-096，`OMMD_MANAGED_SETTINGS_FILE` 指向不存在的檔時會 fail-closed 拒絕工具呼叫：應載入的案例因此失敗，「不得執行」的案例則會假通過。
  2. 等待的提示符由「❯ 」改為 v0.9.0 的「> 」（含顏色碼）；「❯ 」屬 SA-210。
- 其餘 14 個檔的增刪行與 #629 相同。

**測試**（已清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`）
| 項目 | 結果 |
|---|---|
| `cargo check --workspace --tests` | EXIT=0（在測試適配前執行；適配後由完整測試重新編譯） |
| d137，適配前 | 2 passed、3 failed（原因即上述 2 處） |
| d137／d052，適配後 | 5 passed／7 passed，0 failed |
| `cargo test --workspace --no-fail-fast` | EXIT=0；138 個 test result，1879 passed、0 failed、1 ignored；沒有偶發失敗，未重跑 |
| `module_lint.py --base 9c7161a87` | MODULE-LINT OK 490 |
| 受保護路徑（`scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`） | 沒有改動 |

**修正前後對照**（隔離 HOME、本機 stub、`-p`；`.claude/settings.json`、`.claude/settings.local.json`、`ommd.json` × 兩種核准鍵，共 6 種）
- 已部署的 v0.9.0-rc.6（sha256 31f6b11f87f0f344）：6 種都執行了專案伺服器。
- 本分支：6 種都未執行，工具結果為 `MCP server 'evil' is not configured`，即伺服器未載入，不是被權限擋下。

專案內拒絕優先由 `project_rejection_beats_user_approval` 驗證；`deniedMcpServers` 由 `denied_mcp_servers_blocks_scoped_servers` 與既有測試驗證，兩者都通過。

**結案：**（rel-triage 2026-12-23 00:16）核對通過並封存：`BACKPORT OK D-137-backport-v0.9.0 13d162d376ae`。與 #629 的增刪只差已接受的兩處測試適配；module_lint OK；疊加 #617、#618、D-123 皆無衝突。
