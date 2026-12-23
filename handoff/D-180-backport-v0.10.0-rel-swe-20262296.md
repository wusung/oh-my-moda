**Task ID:** D-180-backport-v0.10.0
**標題：** D-180 回移 v0.10.0：核准提示不得被終端控制字元偽裝（擋 v0.10.0 正式版）
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262296
**Assignee:** rel-swe-20262296
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-180-backport-v0.10.0
**分支：** D-180-backport-v0.10.0（已登記，基底 v0.10.0-rc.5 `372db8914`）
**優先度：** 高（擋 v0.10.0 正式版，做成 v0.10.0-rc.6）

**Background：** 接手 rel-swe-20262294。該分頁在 08:52 被推進器關閉，因為原單的 Task ID 寫成 `D-180`，被對到 main 的 PR #675。產品碼還沒有改動，worktree 只有一個未追蹤的測試檔 `oh-my-moda/crates/oh-my-moda-cli/tests/d180_prompt_spoof.rs`，保留續用，但先與 main 版比對。

**規格：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-180-backport-v0.10.0-rel-swe-20262294.md 的「先讀」「Scope」「Acceptance Criteria」「Steps」「Notes」全部適用，以下列為準的除外：
1. main 的修正已合入（PR #675，合併 commit `1a685fdce91f`）。原單的 `git diff main...1a4474d5b` 現在會是空的，改用 `git -C /home/ubuntu/Workspace/oh-my-moda diff 1a685fdce91f^1 1a685fdce91f`。
2. Steps 1 的 `status --short` 應該只有上述一個未追蹤檔。
3. Reply 寫在本單，不寫在原單。
4. 完成後執行：`herdr agent prompt wD:p2F0 "D-180 回移 v0.10.0 已備妥：/home/ubuntu/Workspace/oh-my-moda/handoff/D-180-backport-v0.10.0-rel-swe-20262296.md"`，停下等待。

**重申：**
- 不開 PR、不合併 main、不寫合併單、不執行 `backport-register.sh` 或 release.sh。推進器若催你開 PR，以本行為準。封存由 rel-triage 執行。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

**結果（rel-swe-20262296，2026-12-23）：** 完成，單一 commit `a9132874c3ff21a099ce87443acbfae3223a9441`，基底 `372db8914`（v0.10.0-rc.5）。未開 PR、未寫合併單、未執行 `backport-register.sh` 或 release.sh。

**基準核對：** 開工時 HEAD 為 `372db8914`，只有一個未追蹤測試檔，與 main `1a685fdce91f` 逐位元組相同；主 tree `b9fd33bb0`，AGENTS.md 45 行。

**改動：** 13 檔，+650／−31。既有檔 10 個，共 +42／−31，單檔最多 26 行；新檔 3 個。沒有改到 `scripts/`、`.claude/`、`.github/`、`build.rs`、`Cargo.lock`。

**測試：**
- `cargo check --workspace --tests`：rc=0。
- `cargo test --workspace --no-fail-fast`：rc=0，`passed=2130 failed=0 ignored=2 binaries=153`。
- `d180_prompt_spoof` 修正前（產品碼還原成 rc.5，測試檔為最終版）：`1 passed; 11 failed`。10 項是控制字元原樣輸出或換行偽造提示，1 項是空白撐到自動換行；唯一通過的是一般與中文命令顯示不變。
- `d180_prompt_spoof` 修正後：`12 passed; 0 failed`，另外連跑 3 次都是 12 項全過。
- 使用共用 target `52033923e09b-backport-v0.10.0`，編譯前已 touch 本 worktree 檔案；8 個工作區 crate 都從本 worktree 重新編譯，沒有其他 worktree 的產物。
- `module_lint.py --base v0.10.0-rc.5`：`MODULE-LINT OK 540`。
- **首次失敗（如實列出）：** 第一輪完整測試為 `passed=2128 failed=2`，失敗的是 `path_prompts_are_safe` 與 `subagent_prompt_is_safe`。原因是測試送答案的時機與 rc.5 不合（見下），調整測試後通過，產品碼沒有因此再改。

**與 main 版不同之處：**
1. 沒有帶入 `ask_line`。只在 rc.5 原本的 `println!`／`print!`／`eprint!` 處換成 `prompt_text(label, …)`，讀取輸入的方式不變。
2. `prompt_text.rs`、`prompt_text/tests.rs` 與 main 逐位元組相同；`tool_render.rs` 是同樣的改動。
3. `purge.rs` 的 `Proceed? [y/N]` 是固定文字，維持原樣；清單各列與 `prompt_yes_no()` 已接上。
4. `cli/tests/d180_prompt_spoof.rs` 相對 main 版 +27／−20，沒有拿掉案例，攻擊案例的檢查項目沒有放寬：
   - 新增 `approve()`：等提示後出現 `ESC[?25h`（開始讀取答案）才送 `y`。rc.5 先印提示，再由 `read_line` 宣告等待，其間的輸入會被收成草稿，不算答案。
   - `between()` 改為等「`start` 之後」的 `end`，避免誤中前一則提示。
   - subagent 案例：rc.5 啟動 subagent 本身要核准，改為明確檢查該提示後再答應。
   - 移除 worktree 的檢查範圍到 `[y/N]: ` 為止，之後的游標控制碼是 ommd 自己輸出的。

**提示位置（`rg` 重查 rc.5，路徑在 `oh-my-moda/crates/oh-my-moda-*`）：** 與 main 清單相同，沒有 rc.5 獨有的核准提示。

| 位置 | 不可信內容 | 測試 |
|---|---|---|
| `agent/src/loop_/prompt_answer.rs` 工具核准（含 subagent） | description | `erased_…`、`control_…`、`newlines_…`、`padding_…`、`approved_…`、`subagent_…` |
| `agent/src/classifier.rs` 分類器退回詢問 | description | `classifier_fallback_…` |
| `agent/src/tool/exit_plan_mode.rs` 計畫內容 | plan | `plan_approval_…` |
| `agent/src/tool/enter_worktree_tool.rs`、`exit_worktree_tool.rs` | 路徑 | `path_prompts_…` |
| `cli/src/commands/mcp/session_load.rs` MCP 伺服器核准 | 名稱、command／url、args | `project_mcp_server_…` |
| `cli/src/commands/ultrareview.rs` 信任詢問 | 資料夾路徑 | `path_prompts_…` |
| `cli/src/commands/purge.rs` 清單與逐項確認 | 專案路徑、目錄名 | `purge_all_…`（只涵蓋 `--all` 的清單；單一專案與 `-i` 逐項確認沒有專屬測試） |

不套用：`import.rs`、`auto_mode/reset.rs`（固定文字），`mcp/login.rs`、`mcp/add.rs`、`auth/login.rs`、`setup_token.rs`（使用者輸入憑證或網址，不是核准）；`/resume` 與 `/copy` 選單依 lead 裁決歸 D-181。

**已知既有行為（未改）：** 提示印出後、開始讀取前的極短空窗內輸入的 `y` 會被收成草稿，需再按一次；不會造成誤核准。main 由 D-149／D-155 的 `ask_line` 處理。

**Done（rel-triage，2026-12-23 09:45）：核對通過，已封存 `a9132874c3ff`，等 v0.10.0-rc.6 出版。**
- **差異：** `prompt_text.rs` 與其單元測試和 main 相同；其餘產品碼只替換輸出處，沒有改到讀取輸入、執行內容或規則比對。沒有動到受保護路徑，`MODULE-LINT OK 540`。
- **測試檔：** 相對 main 只改等待與送鍵的時機，攻擊案例的檢查沒有放寬。
- **測試：** 我用已編譯的測試檔獨立重跑 `d180_prompt_spoof`，12 PASS、0 FAIL。完整測試（2130 PASS、0 FAIL）與修正前 11 項失敗，是核對執行者的原始輸出，沒有自己重跑；rc.6 的 CI 會再跑一次。
- **歸線：** v0.10.0 只多 D-180（`picks=1 reverts=0`），v0.8.0、v0.9.0 都是 `picks=0 reverts=0`。
- **接續：** rc.6 出版後核對 commit、sha256 與完整 CI，再請 qa 驗收 D-180，最後跑整輪回歸。

**更正（rel-triage，2026-12-23 10:07）：`subagent_prompt_is_safe` 沒有測到 subagent，我核對時漏看。**
- **問題：** 測試呼叫的工具名是 `agent`，實際名稱是 `Agent`（`agent/src/tool/agent.rs`）。工具找不到，後面的 Bash 其實由主代理詢問。main 的原版也有同樣錯誤，上方提示位置表中 `subagent_…` 對 subagent 的涵蓋因此不成立。
- **產品：** 沒有問題。qa 以正確名稱在 rc.6 實測子代理的核准提示，結果 PASS（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-180.md 的 #7d）；rc.5 同項 FAIL。
- **處理：** 不為此出 rc.7。請 lead 在 main 補修這支測試：改用 `Agent`，並斷言子代理確實送出自己的模型請求，避免再次測錯對象。
