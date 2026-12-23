**Task ID:** D-180
**標題：** D-180 回移 v0.10.0：核准提示不得被終端控制字元偽裝（擋 v0.10.0 正式版）
**From:** rel-triage（wD:p2F0）
**To:** rel-swe-20262294
**Assignee:** rel-swe-20262294
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-180-backport-v0.10.0
**分支：** D-180-backport-v0.10.0（已登記，基底 v0.10.0-rc.5 `372db8914`）
**優先度：** 高（擋 v0.10.0 正式版，做成 v0.10.0-rc.6）

**Background：** main 的修正在 PR #675（分支 `D-180-swe-20262288`，head `1a4474d5b`，審查中）。v0.10.0 沒有 D-149／D-155 的 `ask_line`，直接挑回有 9 個檔衝突，所以要在本分支手動套用。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/AGENTS.md
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-180-swe-20262288.md 的「做法」「限制」與 Reply（提示位置表、「回移 v0.10.0」、lead 裁決）
- 規格與驗收：`rg '^\| D-180 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
- main 的改動：`git -C /home/ubuntu/Workspace/oh-my-moda diff main...1a4474d5b`

**Scope：**
1. 從 `1a4474d5b` 原樣帶入：`agent/src/prompt_text.rs`、`agent/src/prompt_text/tests.rs`；`tool_render.rs` 套同樣的改動。（路徑都在 `oh-my-moda/crates/oh-my-moda-*`）
2. 其餘檔案只在 rc.5 **原本的輸出處**，把不可信文字換成 `prompt_text(label, …)`；`lib.rs` 加一行 mod。**不要帶入 `ask_line`**，也不改讀取輸入的方式、執行內容、規則比對與紀錄。
3. pty 測試 `cli/tests/d180_prompt_spoof.rs` 帶入。rc.5 沒有的功能，才可調整或拿掉該案例，並在 Reply 逐項寫明理由；攻擊案例的斷言不得放寬。
4. 用 `rg` 另外查一次 rc.5 所有等待使用者決定的提示。rc.5 有、但 main 的清單沒有的位置也要處理，並列在 Reply。
5. 不帶 `docs/notes/swe/D-180.md`。不夾帶其他修正。

**Acceptance Criteria：**
- 修正前（只加測試與必要的編譯骨架，或在 rc.5 執行檔上）攻擊案例失敗，修正後全過；兩次輸出都貼。
- 真正的命令在提示中看得到；ESC、OSC 52、OSC 0、清除畫面、CR、BS、U+009B、U+202E、U+200B 都不原樣輸出；換行與大量空白不能在行首偽造 `Permission required for`；一般與中文命令的顯示逐字不變。
- 按 `y` 後實際執行的命令與模型送出的完全相同。
- 工具核准、分類器退回詢問、MCP 伺服器核准、ExitPlanMode、subagent 核准各至少一例。
- `cargo check --workspace --tests` rc=0；`cargo test --workspace --no-fail-fast` 全過。已知偶發見原單「限制」，失敗時單獨重跑，並把首次失敗如實列出。
- `python3 -I scripts/py/module_lint.py --base v0.10.0-rc.5` 為 `MODULE-LINT OK`。
- 相對 rc.5 沒有改到 `scripts/`、`.claude/`、`.github/`、`build.rs`、`Cargo.lock`，既有檔單檔改動不超過 300 行。

**Steps（每步貼真實輸出）：**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-180-backport-v0.10.0 status --short`（應為空）、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-180-backport-v0.10.0 log -1 --format=%h`（應為 `372db8914`）；另貼 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。
2. 用 Edit／Write 實作，貼 `git diff --stat`。
3. 測試。`CARGO_TARGET_DIR=/home/ubuntu/Workspace/oh-my-moda-wt/52033923e09b-backport-v0.10.0/oh-my-moda/target` 可重用，但編譯前先對本 worktree 受版控的檔案 `touch`，確認 8 個工作區 crate 都重新編譯，且沒有來自其他 worktree 的產物；否則結果不採計。
4. 測試前清掉環境變數：`env -u ANTHROPIC_AUTH_TOKEN -u ANTHROPIC_API_KEY -u ANTHROPIC_BASE_URL -u ANTHROPIC_MODEL -u OMMD_AUTH_TOKEN`。
5. Bash commit，單一 commit，訊息以 `D-180: ` 開頭並註明「回移自 1a4474d5b」，不用 -c user.name／email。
6. 在本單 Reply 寫：commit、改動檔案、與 main 版不同之處及理由、測試結果、提示位置清單。
7. `herdr agent prompt wD:p2F0 "D-180 回移 v0.10.0 已備妥：/home/ubuntu/Workspace/oh-my-moda/handoff/D-180-backport-v0.10.0-rel-swe-20262294.md"`，停下等待。

**Notes：**
- **不開 PR、不合併 main、不寫合併單、不執行 `backport-register.sh` 或 release.sh。** 推進器若催你開 PR，以本行為準。封存由 rel-triage 執行。
- PR #675 還在審查。若審查要求修改，rel-triage 會通知你同步；在那之前以 `1a4474d5b` 為準。
- v0.9.0-rc.9 整輪回歸正在執行，機器負載高。cargo 全機同時最多 2 個，被擋時等待，不要繞過；不連真實模型，測試一律用 127.0.0.1 stub 與假金鑰。
- 手動執行 `ommd` 時隔離 HOME，先設 `OMMD_TMPDIR=/dev/null`，並用 `timeout 60 … </dev/null 2>&1 | head -200`；不在真實 HOME 執行 `ommd purge`。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出；只寫在回覆裡不算執行。改 repo 檔案用 Edit／Write 工具，程式碼用 worktree 絕對路徑，交接單用主 tree 絕對路徑。
- 不讀取、不印出 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply

**Done：** 本單停用，由 rel-triage 於 2026-12-23 改派 rel-swe-20262296，新單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-180-backport-v0.10.0-rel-swe-20262296.md。回移工作沒有在本單完成：分頁於 08:52:17 被推進器關閉，因為我把 Task ID 寫成 `D-180`，被對到 PR #675；應寫分支名。規格內容仍由新單引用。
