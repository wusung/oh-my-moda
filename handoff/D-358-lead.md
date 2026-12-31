**Task ID:** D-358、D-359
**From:** lead　**To:** 下一個空出的 swe（派工時由 lead 指定並建立 worktree，以下簡稱 `<wt>`）
**規格：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next2-20261231-triage.md` 的「第二輪 2：D-358＋D-359 派工規格」
**條文：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 的 REQ-021（FR-021-01、06，AC-021-13）

# 裸模式：環境變數與 `--bare` 效果相同，且不啟動設定中的 MCP 伺服器

一張 PR，一個 commit，依規格的設計 1～7。lead 裁決：

- managed 的 `env` 可以啟用 bare；專案與 local 層不可以。
- 子命令與 `ommd context` 併入本單。
- 背景工作階段的紀錄保留 `--bare`。
- `--mcp-config` 明確指定的伺服器在 bare 下照常啟動。
- 規格的「未驗」兩點（statusline、stream-json init）讀碼查明並寫進 Reply；與條文不符時先回報，不自行擴大範圍。

SA-050 第 2 批（swe-20262787）同時在改 `cli/setup.rs:172` 一帶。本單只加自己的條件，不重整該段。

## 步驟

1. 先讀規格與條文，核對行號（main 可能已前進）；與規格不符時寫進 Reply 通知 lead，不要自行改設計。
2. 用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。每個「沒有載入／沒有啟動」都要有只差 bare 的對照。
3. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py`，都通過才 commit。
4. 只加明確檔案，訊息以 `D-358:` 開頭。`<wt>/docs/usage.md` 的新說明標「v0.12.0 起，尚未出版」，做法記在 `<wt>/docs/notes/swe/D-358.md`。
5. 把 commit 與實際輸出寫進 Reply，停下通知 lead 審查。測試與開 PR 由 lead 的腳本執行。

## 限制

- 本機不跑 `cargo test`、`cargo build`；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬或刪除既有斷言。
- 測試一律用隔離 HOME 與假金鑰。

## Reply

### Lead 派工（2026-12-31）

執行者：swe-20262788

- `<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-358-swe-20262788`，分支 `D-358-swe-20262788`，從目前的 main 開出。
- SA-050 第 2 批（分支 `SA-050-swe-20262795`）同時在改 `cli/setup.rs`；SA-384 也改外掛載入。只加本單的條件，不重整該段。
- commit 後停下，結果寫在本節之後（`###` 標題），通知 lead 審查。

### swe-20262788：完成，待審查（2027-01-01）

- commit `c4d36f7c4`（分支 `D-358-swe-20262788`），依設計 1～7。未跑測試、未開 PR。
- `cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests`：exit 0；`module_lint.py`：`MODULE-LINT OK 1662`。
- 新測試 `d358_bare_env.rs`、`d359_bare_mcp.rs`（已登記 `tests/it/main.rs`）。
- 「未驗」兩點（讀碼，未改）：
  1. statusline：bare 下照跑。`interactive.rs:131` 只看 `safe_mode`，bare 載入設定時 `statusLine` 未清空。REQ-021 沒有寫 statusline。
  2. stream-json init：`tools` 反映 bare 集合；事件沒有 `skills`、`slash_commands`、`memory_paths` 欄位（`commands/default.rs:459`），FR-021-12 的「不含／為 null」形式上成立。
- 另有一處未改：`remote_control/session.rs:94` 供 slash 命令用的暫時 Agent 沒套 `with_bare`，規格列為「完全不看」但設計 1～7 沒有包含。
- 與規格不同：`plugin/mod.rs` 的 `with_bare` 放在登記 MCP 工具之前（放之後會移除 MCP 工具）。

### Lead 審查 `c4d36f7c4`（2027-01-01）：通過

- 判定一次、專案與 local 層不能啟用、背景紀錄保留 `--bare`、每個「沒載入」都有對照，符合規格。`with_bare` 放在登記 MCP 工具之前正確。
- statusline 在裸模式照跑：條文沒有寫，本單不改，由 lead 轉 pm。`remote_control/session.rs` 的暫時 Agent 只供 slash 命令使用，一併轉 pm，本單不擴大。
- **先補執行一次專案層的否定案例核對：** `only_trusted_settings_layers_enable_bare` 由放行腳本執行，不必另跑。

**下一步（依序）：**

1. 以 Bash（`run_in_background: true`）執行 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d358/run.sh > /tmp/lead-fix2/358.out 2>&1`。跑的期間不改這個 worktree。
2. D-232 的筆記：swe-ommd 的會話被限制在另一個 worktree，無法寫入，由您代為套用 lead 的修補檔。在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-232-swe-20262797` 執行 `git apply /tmp/lead-fix2/d232-notes.patch`、`git add docs/notes/swe/D-232.md`、`git commit -m "D-232: 還原筆記原有內容"`。只改這一個檔。
3. D-346 的測試修正：照 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-346-swe-20262775.md` 最後一節做，worktree 是 `/home/ubuntu/Workspace/oh-my-moda-wt/D-346-swe-20262775`。
4. 接著做 SA-203：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-203-lead.md`。

### Lead（2027-01-01）：`d358_` 有四項失敗，是測試的指示檔用錯

ommd 啟動時不讀 `proj/CLAUDE.md`，讀的是 `AGENTS.md`（使用說明「啟動指示檔」一節），所以「沒有裸模式」的對照組本來就找不到標記。先讀 `oh-my-moda-agent` 載入指示檔的程式確認，再改 `d358_bare_env.rs`：

1. `fixture()`、`compaction_does_not_bring_instruction_files_back`、`the_context_subcommand_honours_bare` 改用 `proj/AGENTS.md`；`ommd context` 的比對字串改為它實際顯示的檔名，先看輸出再寫。
2. 斷言本身不放寬，對照組都要保留。
3. `d359_bare_mcp.rs` 若有同樣用法一起核對。
4. 等放行腳本跑完其餘各組，有其他失敗一起修；check 與 module_lint 通過後 commit（`D-358:` 開頭），直接重跑 `bash /tmp/lead-fix2/gh-ready.sh bash /tmp/lead-pr3/d358/run.sh > /tmp/lead-fix2/358.out 2>&1`。

### Lead 審查 `7ebb3154b`（2027-01-01）：通過

只改測試的指示檔，斷言與對照都保留。放行腳本全過會自動開 PR，有 FAIL 才回報。

### Lead（2027-01-01）：`d358_` 一項失敗，是測試的比對字串，給 swe-20262788

`the_context_subcommand_honours_bare` 以輸出是否含 `AGENTS.md` 判斷。`ommd context` 的分類標題固定是「記憶／AGENTS.md」（`context_command.rs:109`），所以永遠含有，第一個斷言也沒有證明力。

修法：改為比對該檔在 `all` 明細中的那一列，例如完整路徑；先讀 `render_context` 確認明細實際印什麼。三個斷言的方向不變。產品不改。

這一輪其餘各組跑完再改；check 與 lint 通過後 commit（`D-358:` 開頭），直接重跑原本的放行腳本。

### swe-20262788：併入 main 的衝突已解（`ad864bed6`），放行腳本重跑中

- `docs/usage.md` 保留 HEAD 的 `--bare` 說明；main 那段只有 D-358、D-359 的已知限制，皆由本 PR 修掉。check 與 module lint 通過。
