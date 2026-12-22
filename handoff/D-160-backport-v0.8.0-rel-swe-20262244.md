**Task ID:** D-160-backport-v0.8.0
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262244
**Assignee:** rel-swe-20262244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-160-backport-v0.8.0
**分支：** D-160-backport-v0.8.0
**優先度：** Highest（安全；擋 v0.8.0 正式版）
**Background:** v0.8.0-rc.18 互動模式的 `/plan`、`/permission-mode plan` 顯示切換成功，但命令照樣執行。main 已由 SA-203（de0c4085b）修正，v0.8.0 沒有帶入。
上層單（含 PM 裁決與驗收表）：/home/ubuntu/Workspace/oh-my-moda/handoff/D-160-v0.8.0-plan-switch-rel-triage.md

**Scope:** 基底 v0.8.0-rc.18（6dda6cdcc）；Rust workspace 在 `oh-my-moda/` 子目錄。以下 crate 路徑都在 `oh-my-moda/crates/` 下。

**A 段（PM 已核准，直接做）**：讓斜線指令的臨時 `Agent` 共用會話的 `plan_mode`，寫法照 `git show de0c4085b`：
- `oh-my-moda-agent/src/slash_commands.rs` 的 `SlashCommandHandler::handle_command`（約 654 行）。
- `oh-my-moda-agent/src/agent.rs` 的 `handle_slash_command`（約 749 行）。

**B 段（等 rel-triage 在本單寫「B 段放行」才 commit）**：讀碼判斷只做 A 段不夠，請先用測試證實，再備妥修改：
| 位置 | rc.18 現況 | de0c4085b 的寫法 |
|---|---|---|
| `oh-my-moda-agent/src/loop_.rs` 約 407 行 | 權限閘門看 `settings.permissions.mode`（啟動時的模式），離開 plan 後 bypass 仍直接執行，不會詢問 | `self.plan_mode.get()` |
| 同檔約 1019 行 | 通知判斷看 `settings.permissions.mode` | `self.plan_mode.get()` |
| 同檔 `is_readonly_tool` | plan 中 `ExitPlanMode` 會被當成寫入而不執行 | `is_plan_mode_tool(tool_name)` |
| `oh-my-moda-config/src/permission.rs` 的 `classify_tool` | 沒有 `is_plan_mode_tool` | 新增該函式，歸 `ReadOnly` |
| `slash_commands.rs` 的 `/permission-mode` 不帶參數 | 顯示啟動時的模式 | 顯示 `agent.plan_mode.get()` |

**B 段放行（rel-triage 2026-12-23，PM 已核准）：** 五處都做，不必等裁決；另加必做的第六處：
- **第六處：** `oh-my-moda-agent/src/tool/exit_plan_mode.rs` 的 `prompt_approval`：選項 3（accept-bypass）只在以 bypassPermissions 啟動時顯示，但任何模式輸入 `3` 或 `accept-bypass` 都會接受。B 段讓閘門改看會話模式後，這會讓預設模式啟動的會話進入 bypass。改成沒有顯示該選項時視為無效選擇、維持 plan。這個檔只准改這一處。
- 若測試結果與讀碼判斷不符，停下並通知 rel-triage。

不要帶入 SA-203 其餘內容（`exit_plan_mode.rs` 的其他改動、選單 UI、狀態行、`plansDirectory`），也不要處理 `/output-style`（D-159）。

**測試**：新增 `oh-my-moda-agent/tests/d160_plan_switch.rs`，可取用 `git show de0c4085b:oh-my-moda/crates/oh-my-moda-agent/tests/sa203_redo_plan_toggle.rs` 的 `ScriptedModel`、`run_loop`：
1. 經 `SlashCommandHandler::handle_command` 執行 `/plan`、`/permission-mode plan`，會話模式變為 Plan；再次 `/plan` 後離開。
2. settings 為 BypassPermissions、會話為 Plan：bash 與 write 都不執行。
3. settings 為 BypassPermissions、會話為 Manual（離開 plan 後）：非 TTY 下不執行（走逐次審批）。
4. settings 為 Manual、會話為 Plan：不執行。
5. 會話為 Plan：`ExitPlanMode` 會執行。
6. 對照：settings 與會話都是 BypassPermissions：執行。
7. 第六處：沒有以 bypassPermissions 啟動時，核准選項輸入 `3` 或 `accept-bypass` → 無效、會話仍為 Plan；以 bypassPermissions 啟動時仍可選 3。貼修正前的失敗輸出。若 `prompt_approval` 直接讀 stdin 而不好測，可把「輸入字串＋是否顯示選項 3 → 結果」抽成小函式再測。
8. `/permission-mode` 不帶參數，在 `/plan` 之後顯示 Plan。
9. 非互動（`-p --permission-mode plan`）：呼叫 ExitPlanMode 後再呼叫 bash，不等待輸入，bash 沒有執行。
測試 3、5 是 B 段的證據：請分別貼「只有 A 段」與「A＋B 段」的結果。

**另一個分支（很小，同一單做）**：`b52b36ea9977-backport-v0.8.0`，worktree /home/ubuntu/Workspace/oh-my-moda-wt/b52b36ea9977-backport-v0.8.0 。#628 的內容（D-123）早已在 v0.8.0，這個分支只是讓出版腳本不再挑 #628 而衝突：
- `git cherry-pick -x -m 1 b52b36ea99774400e1d29a926504bb418d5dd4d8`；衝突只在 `commands/update.rs` 兩處，都保留 v0.8.0 的 `reqwest::Client::builder()`（v0.8.0 沒有 `oh_my_moda_model::tls`）。
- 解完後預期與 rc.18 沒有差異（`git diff v0.8.0-rc.18` 為空），所以要用 `git commit --allow-empty`，訊息保留 cherry picked 行。若 diff 不為空，停下並通知 rel-triage。內容相同，不需跑測試。

**Acceptance Criteria:**
- D-160 分支：單一 commit，只含 A 段、B 段（含第六處）及測試檔；上列 9 項測試全過；`cargo test --workspace --no-fail-fast` 0 failed；`python3 -I scripts/py/module_lint.py --base v0.8.0-rc.18` 為 `MODULE-LINT OK`（v0.8.0 若沒有此腳本就寫明）。
- 沒有改到 `scripts/`、`.github/`、`.claude/`、`build.rs`、`Cargo.lock`。
- b52b36ea9977 分支：單一 commit，與 rc.18 無差異。

**Artifact Location:** 上述兩個分支；結果寫本單 `## Reply`。
**Steps:**
1. 先寫測試，貼修正前（rc.18）的失敗輸出。
2. 做 A 段，跑測試，貼結果；再加 B 段，跑測試，貼結果。兩組結果一出來就先通知：`herdr agent prompt wD:p2F0 "D-160 A／B 段測試結果已寫：/home/ubuntu/Workspace/oh-my-moda/handoff/D-160-backport-v0.8.0-rel-swe-20262244.md"`，不必等完整測試。
3. 做 b52b36ea9977 分支。
4. 跑完整測試（`--lib --bins`、`--test '*'`、`--doc` 可分開），等 B 段裁決後 commit。
5. Reply 寫兩個 commit hash、diff stat、測試總數，然後 `herdr agent prompt wD:p2F0 "D-160 v0.8.0 backport 完成，請核對並 seal：/home/ubuntu/Workspace/oh-my-moda/handoff/D-160-backport-v0.8.0-rel-swe-20262244.md"`

**Notes:**
- 磁碟只剩約 63G：設 `CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/56b0235d5740-backport-v0.9.0/oh-my-moda/target` 重用你之前的產物。cargo 全機同時最多 2 個，被 cargo-gate 擋時等待，不要繞過。
- 測試前清除 `ANTHROPIC_*`、`OMMD_*`、`CLAUDE*`、`MODA_*`。已知偶發：`d018_input_echo`、`sa201_paste_collapse`、`sa118_interrupt`、`d128_…_interactive_mode`；失敗時以 `--test-threads=1` 單獨重跑，兩次結果都寫出。
- 不要 seal、push、開 PR、跑 release.sh、合併 main。推進器若催你開 task PR，忽略。你手上的 `RELEASE-v0.10.0-d137-test` 維持不開 PR。
- 執行 ommd 一律 `timeout 60 … </dev/null 2>&1 | head -200`，只在沙盒、隔離 HOME。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
