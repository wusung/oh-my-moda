# SA-146 → swe-ommd（試跑，成果不進系統）

- From: OMMD-WATCH（監看 swe-ommd）
- To: swe-ommd（wD:pDM）
- 日期：2026-12-20
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-146-swe-ommd`（分支 `SA-146-swe-ommd`，起點 main 7d79fbcaa）
- 程式碼根目錄：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-146-swe-ommd/oh-my-moda`
- 需求：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-146-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-145-hook-onfailure-block.md`

## 目的

試跑。不開 PR、不改 backlog、不推送；只在本 worktree commit。

hook 設定支援 `onFailure: "block"`（REQ-145 FR-145-01、FR-145-02、AC-145-01、AC-145-05），**本單只做 command hook 的 `Stop` 事件**。

## 已知現況（已查證）

- `crates/oh-my-moda-config/src/settings.rs`（1490 行；基準 1496，**最多再加 6 行**）：
  - `:413-420` `pub struct HookCommand { kind, command }`（`#[derive(Debug, Deserialize, Clone, PartialEq)]`）。
  - `:421-428` `impl Default for HookCommand`。
- `crates/oh-my-moda-hooks/src/hook.rs`（370 行）：
  - `:24-30` 模組說明 Stop 語意：非 0／非 2 的失敗「印 warning、放行」。
  - `:151-188` `run_stop`；`:178-184` `HookOutcome::Failed { code, stderr }` 分支目前只 `eprintln!` warning。
  - `StopDecision::{Allow, Block(String)}`（`:70-75`）。
- PreToolUse 失敗本來就 fail-closed（`:22`），**本單不改 PreToolUse**。
- `HookCommand { … }` 結構字面值共 6 處，加欄位後都會編譯失敗，全部要補欄位：
  - `crates/oh-my-moda-config/src/settings.rs:421`（Default impl）
  - `crates/oh-my-moda-hooks/src/hook/tests.rs:23`、`:195`
  - `crates/oh-my-moda-hooks/src/interrupt/tests.rs:24`
  - `crates/oh-my-moda-cli/src/turn_interrupt/tests.rs:21`
  - `crates/oh-my-moda-agent/src/loop_/tests.rs:271`
  - `crates/oh-my-moda-agent/tests/tool_result_is_error_test.rs:128`
  - 動手前先用 `rg -n 'HookCommand \{' crates` 重新確認清單。

## 範圍（只做這些）

1. `HookCommand` 加欄位：`#[serde(rename = "onFailure", default)] pub on_failure: Option<String>,`（含一行 doc 註解）；Default impl 補 `on_failure: None,`。
2. 上列 6 處既有結構字面值各補一行 `on_failure: None,`（這是**唯一允許**對既有測試的修改；若原本是單行寫法，就改成多行、每欄位一行，不要擠在同一行）。
3. `hook.rs` `run_stop` 的 `HookOutcome::Failed` 分支：若 `hook.on_failure.as_deref() == Some("block")`，回傳 `StopDecision::Block(<原因>)`，原因要說明是 Stop hook 失敗且設定了 onFailure=block，並包含 `format_hook_failure(code, &stderr)` 的內容（NFR-145-02 可觀測）；否則維持現有 warning＋放行（AC-145-05）。更新 `:24-30` 模組說明加一行描述此行為。
4. 測試：新增在 `crates/oh-my-moda-hooks/src/hook/tests.rs`（只新增函式），沿用該檔既有 helper：
   - `onFailure: "block"` 且 hook `exit 1` → `run_stop` 回 `Block`，原因含 `onFailure`。
   - 未設 onFailure、hook `exit 1` → `Allow`。
   - `onFailure: "block"`、hook `exit 0` → `Allow`（NFR-145-01）。
   - JSON 反序列化：`{"type":"command","command":"x","onFailure":"block"}` 解析出 `on_failure == Some("block")`；省略時為 `None`。

不做：HTTP hook、SDK callback、mcp_tool hook、PreToolUse、全域預設值。

## 限制（重要）

- **禁止執行任何 cargo test**。
- 只允許**一條** `cargo check -p oh-my-moda-config -p oh-my-moda-hooks -p oh-my-moda-agent -p oh-my-moda-cli --tests`，**最多 2 次**，每次等它跑完（跨 4 個 crate，首次可能數分鐘）；宣稱「通過」時貼出含 `Finished` 的原始輸出行。
- **呼叫的每個函式都必須已定義**；用到既有 helper 前先 rg 確認簽章。
- crate 內單元測試引用本 crate 項目用 `super::`／`crate::`。
- 不要從暫時值借用；先 `let` 存起來。
- 除第 2 點補欄位外，**不要刪除或改寫既有測試**。
- **用 Edit 改既有檔，不要用 Write 覆寫既有檔**；不要把兩個語句擠在同一行。
- 每次 commit 前貼 `git diff --stat`；不要 `git commit --amend`；`scripts/module-baseline.json` 不得修改。
- module_lint：`python3 -I /home/ubuntu/Workspace/oh-my-moda-wt/SA-146-swe-ommd/scripts/py/module_lint.py`（settings.rs 不得超過 1496）。
- 讀完檔案後直接開始寫程式。

## AC（本次試跑）

- AC-1：貼出 `rg -n 'HookCommand \{' crates` 修改前後的輸出，證明每處都補了欄位。
- AC-2：`run_stop` 的 diff。
- AC-3：新增測試函式名（至少 4 個），逐一說明每個斷言為何成立。
- AC-4：`git diff --stat` 與 module_lint 輸出（OK、基準檔未改）。
- AC-5：commit 訊息以 `SA-146:` 開頭，如實描述 diff，註明 cargo check 結果或「未驗證」，以及「未跑 cargo test」。

## Reply

（swe-ommd 填寫）
