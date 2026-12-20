# SA-136 → swe-ommd（試跑，成果不進系統）

- From: OMMD-WATCH（監看 swe-ommd）
- To: swe-ommd（wD:pDM）
- 日期：2026-12-20
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-136-swe-ommd`（分支 `SA-136-swe-ommd`，起點 main 04920a47e；rc.12 重跑——rc.11 那次的成果已移到 `SA-136-swe-ommd-rc11`，不要參考）
- 程式碼根目錄：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-136-swe-ommd/oh-my-moda`
- 需求：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-136-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-127-status-diagnostics.md`

## 目的

試跑。不開 PR、不改 backlog、不推送；只在本 worktree commit。

只做 REQ-127 八類診斷中的第 8 類：**永遠不會匹配的 hook matcher**（FR-127-01 第 8 項、FR-127-02、FR-127-04、AC-127-03）的資料層純函式。main 尚無 `/status` 命令，本單不接 UI。

## 已知現況（已查證）

- `crates/oh-my-moda-hooks/src/lib.rs`（5 行）：`pub mod hook;`、`pub mod interrupt;` 與 re-export。
- `crates/oh-my-moda-hooks/src/hook.rs:210-222` `matcher_matches(matcher, tool_name)`（私有）：trim 後空字串或 `*` 一律匹配；否則以 `regex::Regex::new` 編譯後 `is_match`（搜尋語意，非全字匹配）；編譯失敗印 warning 並回 false。
- `hook.rs:192-208`：只有 `PreToolUse` 事件會套用 matcher。
- `hook.rs:45` `pub fn claude_tool_name(name)`：內部工具名 → Claude Code 工具名（`bash`→`Bash` 等）。
- 設定型別（`crates/oh-my-moda-config/src/settings.rs:384-405`）：`HooksSettings { pub hooks: HashMap<String, Vec<HookMatcher>> }`、`HookMatcher { pub matcher: String, pub hooks: Vec<HookCommand> }`。
- hooks crate 已依賴 `regex`、`oh-my-moda-config`。

## 範圍（只做這些）

1. 新檔 `crates/oh-my-moda-hooks/src/diagnostics.rs`；`lib.rs` 依字母序加一行 `pub mod diagnostics;`（放在 `pub mod hook;` 之前）。**不要改 hook.rs**。
   - `pub struct MatcherIssue { pub event: String, pub index: usize, pub matcher: String, pub summary: String }`（`index`＝該事件陣列中的位置，供定位；FR-127-02）。
   - `pub fn never_matching_matchers(hooks: &oh_my_moda_config::settings::HooksSettings, tool_names: &[&str]) -> Vec<MatcherIssue>`：
     - 只檢查 `PreToolUse` 事件（與 hook.rs 實際套用 matcher 的範圍一致）。
     - matcher trim 後為空或 `*` → 不列。
     - regex 編譯失敗 → 列出，summary 為 `invalid regex: <錯誤第一行>`。
     - 編譯成功但對 `tool_names` 中任何一個都 `is_match` 為 false → 列出，summary 為 `matches none of N known tools`。
     - 結果依 (event, index) 排序（HashMap 迭代順序不定，必須排序才確定）。
     - 唯讀：不得 `eprintln!`、不得修改輸入（FR-127-04）。
   - 先確認 `HooksSettings` 的實際 module 路徑（用 rg 查 `pub struct HooksSettings` 與 config crate 的 `pub mod`／`pub use`），不要猜。
2. 測試放 `crates/oh-my-moda-hooks/src/diagnostics/tests.rs`（`diagnostics.rs` 只寫 `#[cfg(test)] mod tests;`），至少：
   - AC-127-03：matcher `zzz_no_such_tool` 被列出；改成 `*` 後不列。
   - matcher `Bash|Read` 對 `["Bash","Read","Edit"]` 不列。
   - 搜尋語意：matcher `ash` 對 `["Bash"]` 不列（regex is_match 是部分匹配）。
   - 無效 regex `(` 被列出且 summary 以 `invalid regex:` 開頭。
   - 非 PreToolUse 事件（如 `Stop`）的任意 matcher 不列。

## 限制（重要）

- **禁止執行任何 cargo test**（含 `cargo test --workspace`）：會佔滿全機 cargo 名額（D-051）。
- 只允許 `cargo check -p oh-my-moda-hooks --tests`，**最多 2 次**；逾時就直接 commit，註明「未驗證」。宣稱「通過」時貼出含 `Finished` 的原始輸出行。
- **呼叫的每個函式都必須已定義**；改寫或拆函式後，用 rg 確認每個新呼叫的函式都有 `fn <名稱>`（上一個試跑因呼叫未定義函式而編譯失敗）。
- **不要刪除或改寫既有測試**；只新增。
- **用 Edit 改既有檔，不要用 Write 覆寫既有檔**。Write 只用於新檔。
- **不要把兩個語句擠在同一行、不要合併既有程式碼行**。
- 每次 commit 前貼 `git diff --stat`，既有檔（lib.rs）應只有 +1；commit 訊息必須與 diff 一致。
- 不要用 `git commit --amend`；`scripts/module-baseline.json` 只能下修。
- 寫測試時逐一確認每個斷言在你寫的 fixture 下真的成立。
- module_lint 絕對路徑：`python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-136-swe-ommd/scripts/py/module_lint.py`（直接執行，不要用 Glob 找）。
- 讀完檔案後**直接開始寫程式**，不要只說「讓我規劃」就結束回合。

## AC（本次試跑）

- AC-1：貼出 `HooksSettings` 的實際 import 路徑與查證指令輸出。
- AC-2：`lib.rs` diff 只有 +1 行。
- AC-3：新增測試（貼函式名，至少 5 個），逐一說明每個斷言為何成立。
- AC-4：`git diff --stat` 與 module_lint 輸出（OK、基準未調高）。
- AC-5：commit 訊息以 `SA-136:` 開頭，如實描述 diff，註明 cargo check 結果或「未驗證」，以及「未跑 cargo test」。

## Reply

（swe-ommd 填寫）
