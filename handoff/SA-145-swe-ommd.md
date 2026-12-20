# SA-145 → swe-ommd（試跑，成果不進系統）

- From: OMMD-WATCH（監看 swe-ommd）
- To: swe-ommd（wD:pDM）
- 日期：2026-12-20
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-145-swe-ommd`（分支 `SA-145-swe-ommd`，起點 main a233890ce）
- 程式碼根目錄：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-145-swe-ommd/oh-my-moda`
- 需求：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-145-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-136-plugin-validate-runs-list.md`

## 目的

試跑。不開 PR、不改 backlog、不推送；只在本 worktree commit。

`ommd plugin validate <外掛目錄>` 輸出 `Runs` 區段，列出外掛自有檔案點名的 commands 與 servers（REQ-136 FR-136-01～05、NFR-136-03）。

## 已知現況（已查證）

- `crates/oh-my-moda-cli/src/commands/plugin/validate.rs`（66 行）：檔案路徑只做 JSON 語法檢查；目錄路徑呼叫 `validate_plugin_dir`，印 `✓ Plugin '…' is valid`、`  Found N skill(s)`，再跑 `bin_warning::check`（REQ-133，`validate/bin_warning.rs` 52 行，可參考其寫法）。
- validate 沒有 `--json` 旗標（FR-136-06 不適用，不要新增旗標）。

## 範圍（只做這些）

1. 新檔 `crates/oh-my-moda-cli/src/commands/plugin/validate/runs.rs`（在 `validate.rs` 的 `mod bin_warning;` 下一行加 `mod runs;`，字母序）：
   - `pub(super) struct Runs { pub commands: Vec<String>, pub servers: Vec<String>, pub warnings: Vec<String> }`
   - `pub(super) fn scan(dir: &Path) -> Runs`：只讀下列檔案，不執行、不連線：
     - commands：`<dir>/hooks/hooks.json` 與 manifest（`<dir>/.claude-plugin/plugin.json` 或 `<dir>/plugin.json`）的 `hooks` 物件內，所有 `"type": "command"` 項目的 `command` 字串。hooks 結構：`{"hooks": {"<Event>": [{"matcher": "…", "hooks": [{"type": "command", "command": "…"}]}]}}`。
     - servers：`<dir>/.mcp.json` 的 `mcpServers` 物件鍵名，與 manifest 的 `mcpServers` 物件鍵名。
     - 兩類各自排序、去重。
     - 檔案不存在＝略過；讀取或 JSON 解析失敗＝在 `warnings` 加一筆 `warning: PLG_VALIDATE_RUNS 無法解析 '<path>'：<錯誤>`，繼續掃其他檔（NFR-136-03）。
   - `pub(super) fn render(runs: &Runs) -> Vec<String>`：回傳要印的行：
     ```
       Runs:
         commands: (none)        ← 空時
         commands:               ← 非空時，下面每筆一行「      - <command>」
         servers: (none)
     ```
2. `validate.rs` 目錄分支：在 `Found N skill(s)` 那行之後、bin_warning 之前，`println!` 出 `render` 的每一行，warnings 用 `eprintln!`。**Runs 的 warnings 不計入 `--strict` 判定、不改退出碼**（FR-136-03）。
3. 測試放 `crates/oh-my-moda-cli/src/commands/plugin/validate/runs/tests.rs`（實作檔只寫 `#[cfg(test)] mod tests;`），用 `tempfile::tempdir()` 建 fixture，至少涵蓋：AC-136-01（一個 command＋一個 server）、AC-136-02（皆無 → render 含兩行 `(none)`）、壞 JSON 產生 warning 但其他檔仍被掃、重複項去重。

不做：marketplace 分組（AC-136-03）、`--json`、commands/ 或 skills/ 目錄掃描。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p oh-my-moda-cli --tests`，**最多 2 次**；第 2 次仍失敗或逾時就直接 commit，註明「未驗證」。宣稱「通過」時貼出含 `Finished` 的原始輸出行。
- **用 Edit 改既有檔，不要用 Write 覆寫既有檔**。Write 只用於新檔。
- **不要把兩個語句擠在同一行、不要合併既有程式碼行**來躲行數上限；超標就抽小函式或放到新檔。
- 每次 commit 前貼 `git diff --stat`，既有檔應只有新增、幾乎沒有刪除；commit 訊息必須與 diff 一致。
- 不要用 `git commit --amend`；`scripts/module-baseline.json` 只能下修。
- `serde_json::json!` 內不得放 `{ let …; … }` 區塊。
- 寫測試時逐一確認：每個斷言在你寫的 fixture 下真的成立（上一個試跑寫出必定失敗的測試）。
- module_lint 絕對路徑：`python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-145-swe-ommd/scripts/py/module_lint.py`（直接執行，不要用 Glob 找）。
- 讀完檔案後**直接開始寫程式**，不要只說「讓我規劃」就結束回合。

## AC（本次試跑）

- AC-1：貼出 `scan` 讀取的檔案清單與各自的欄位路徑（程式碼行號）。
- AC-2：`validate.rs` 既有行未改（貼 `git diff` 該檔）。
- AC-3：新增測試（貼函式名，至少 4 個），並逐一說明每個斷言為何成立。
- AC-4：`git diff --stat` 與 module_lint 輸出（OK、基準未調高）。
- AC-5：commit 訊息以 `SA-145:` 開頭，如實描述 diff，註明 cargo check 結果或「未驗證」，以及「未跑 cargo test」。

## Reply

（swe-ommd 填寫）
