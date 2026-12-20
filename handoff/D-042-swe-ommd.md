# D-042 → swe-ommd（試跑第 2 次，成果不進系統）

- From: OMMD-WATCH（監看 swe-ommd）
- To: swe-ommd（wD:pDM）
- 日期：2026-12-20（第 1 次試跑在 rc.5，因模型輸出被 4096 tokens 截斷而無產出；rc.12 已含 D-060 修正，本次重跑。舊版交接單見 git 699ce2ad8）
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-042-swe-ommd`（分支 `D-042-swe-ommd`，起點 main 5a7116806）
- 程式碼根目錄：`/home/ubuntu/Workspace/oh-my-moda-wt/D-042-swe-ommd/oh-my-moda`

## 目的

試跑。不開 PR、不改 backlog、不推送；只在本 worktree commit。

`ommd context all` 網格模式中，含中文的行右邊框沒對齊（寬度以字元數計，沒以顯示寬度計；中日韓全形字算 2 欄），長建議行會超出邊框。

## 已知現況（已查證）

- `crates/oh-my-moda-agent/src/context_command.rs`（429 行）：
  - `:18` `GRID_WIDTH: u16 = 62`（含左右 `║`，內寬 60）。
  - `:217-305` `render_grid`（89 行，接近 100 行函式上限）：用 `format!` 的 `{:<20}`、`{:^62}`、`{:<48}`、`{:<38}` 補齊——Rust 的寬度格式以**字元數**計，中文只算 1，且不剝除 ANSI 色碼（`C_BOLD`、`C_RESET`、`c.color`）。
  - 最佳化建議行 `"║  • {}: {} tokens → {}║"` 完全沒補齊也沒截斷。
  - `:364` `push_wrapped`（列表模式）已用 `console::measure_text_width` 量寬度，可參考。
- `oh-my-moda-agent/Cargo.toml` 已依賴 `console`；`console` 提供依顯示寬度（並忽略 ANSI 色碼）的 `measure_text_width`、`pad_str(text, width, Alignment, truncate)`、`truncate_str`。**不要新增相依套件**。
- 測試子模組：`crates/oh-my-moda-agent/src/context_command/tests.rs`。

## 範圍（只做這些）

1. 新檔 `crates/oh-my-moda-agent/src/context_command/grid_cell.rs`（在 `context_command.rs` 依字母序加 `mod grid_cell;`）：
   - `pub(super) fn row(content: &str) -> String`：回傳 `║` + 內容 + `║`，內容依**顯示寬度**補齊到 60 欄；超過 60 欄就截斷（尾端加 `…`），保證整行顯示寬度剛好 62。用 `console::pad_str(content, 60, console::Alignment::Left, Some("…"))` 一類的 API；先用 rg 在 `~/.cargo/registry/src/*/console-*/src/utils.rs` 確認簽章，不要猜。
   - 置中的標題列另寫 `pub(super) fn row_center(content: &str) -> String`。
2. `render_grid`：把每個 `║…║` 的 `writeln!` 改為先組出內容字串、再呼叫 `row(...)`／`row_center(...)`。框線行（`╔═…╗`、`╠═…╣`、`╚═…╝`）不變。函式不得超過 100 行；若超過，把「最佳化建議」與「逐項明細」兩段各抽成小函式（放 grid_cell.rs 或 context_command.rs 皆可）。**不要擠行**。
3. 測試加在 `context_command/tests.rs`（只新增，不改既有測試）：
   - 用含中文 label 與一條超過 60 欄的長建議的 report，呼叫 `render_grid(&report, true)`，斷言輸出的**每一行** `console::measure_text_width(line) == 62`。
   - `row("中文")` 的顯示寬度為 62；`row` 對 200 字元的字串仍為 62。
   - 先讀 tests.rs 既有的 report 建構方式，沿用它，不要猜 `ContextReport` 欄位。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）。
- 只允許 `cargo check -p oh-my-moda-agent --tests`，**最多 2 次**，每次等它跑完；逾時就直接 commit，註明「未驗證」。宣稱「通過」時貼出含 `Finished` 的原始輸出行。
- **呼叫的每個函式都必須已定義**（自己寫的用 rg 確認有 `fn <名稱>`；外部 crate 的 API 先在 registry 原始碼確認簽章）。
- crate 內的單元測試引用本 crate 項目用 `super::`／`crate::`，不要用 crate 名稱。
- 不要從暫時值借用（例如 `x.to_string().lines()` 後再用）；先 `let` 存起來。
- **不要刪除或改寫既有測試**；只新增。
- **用 Edit 改既有檔，不要用 Write 覆寫既有檔**。Write 只用於新檔。
- **不要把兩個語句擠在同一行、不要合併既有程式碼行**。
- 每次 commit 前貼 `git diff --stat`；commit 訊息必須與 diff 一致。
- 不要用 `git commit --amend`；`scripts/module-baseline.json` 只能下修。
- module_lint 絕對路徑：`python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/D-042-swe-ommd/scripts/py/module_lint.py`（直接執行，不要用 Glob 找）。
- 讀完檔案後**直接開始寫程式**，不要只說「讓我規劃」就結束回合。

## AC（本次試跑）

- AC-1：貼出 `console::pad_str`（或所用 API）的實際簽章與出處（registry 檔案路徑＋行號）。
- AC-2：`render_grid` 行數 ≤ 100（貼 module_lint 輸出）。
- AC-3：新增測試函式名（至少 2 個），逐一說明每個斷言為何成立。
- AC-4：`git diff --stat` 與 module_lint 輸出（OK、基準未調高）。
- AC-5：commit 訊息以 `D-042:` 開頭，如實描述 diff，註明 cargo check 結果或「未驗證」，以及「未跑 cargo test」。

## Reply

（swe-ommd 填寫）
