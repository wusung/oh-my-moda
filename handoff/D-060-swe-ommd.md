# D-060 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-20
**Task:** D-060 Redo（defect，High，v0.8.0）的一部分：主迴圈 `max_tokens` 預設值依模型上限計算的純函式，以及 critique 不讀 `CLAUDE_CODE_MAX_OUTPUT_TOKENS`。
**性質：試跑。** 成果不進系統：不開 PR、不改 backlog、不 push、不通知 lead／platform。正式 Redo 由 swe-20262003 處理中，本單只比對 ommd 的做法。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd`（分支 `D-060-swe-ommd`，從 main 0efa950dd 開，已建好）。下文 `$WT=/home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd/oh-my-moda`。

## 背景（OMMD-WATCH 以 main 0efa950dd 核對）
- `$WT/crates/oh-my-moda-model/src/max_tokens.rs`（19 行）：`DEFAULT_MAX_TOKENS = 32_000`；`resolve_max_tokens(default)` 依序讀 `OMMD_MAX_TOKENS`、`CLAUDE_CODE_MAX_OUTPUT_TOKENS`，只採用 ≥1 的整數，都沒有就回 `default`。
- `$WT/crates/oh-my-moda-model/src/anthropic.rs`：
  - struct 欄位 `default_max_tokens: u32`（約 :222）；
  - `with_timeouts` 建構（約 :256）；
  - `with_default_max_tokens`（約 :275）；
  - 請求 body `"max_tokens": resolve_max_tokens(self.default_max_tokens)`（約 :419）；
  - `fn with_model` 用**結構字面值**複製一份 `AnthropicModel`（約 :459-469）。
- `$WT/crates/oh-my-moda-cli/src/commands/auto_mode/critique.rs:47-48`：`AnthropicModel::new(...).with_default_max_tokens(CRITIQUE_MAX_TOKENS)`（16384）。因為 `resolve_max_tokens` 也讀 `CLAUDE_CODE_MAX_OUTPUT_TOKENS`，critique 會被這個 CC 變數改掉，這是缺陷。Lead 裁決：critique 只認 `OMMD_MAX_TOKENS`，否則用 16384。

## 修正範圍（本試跑）
1. `max_tokens.rs`：
   - 新增純函式 `pub fn pick_max_tokens(ommd: Option<&str>, cc: Option<&str>, default: u32) -> u32`：先看 ommd、再看 cc，各自 trim 後只採用 ≥1 的整數，都沒有就回 default。
   - `resolve_max_tokens(default)` 改成讀兩個環境變數後呼叫 `pick_max_tokens`，行為不變。
   - 新增 `pub fn resolve_max_tokens_ommd_only(default: u32) -> u32`：只讀 `OMMD_MAX_TOKENS`，cc 傳 `None`。
   - 新增純函式 `pub fn default_from_limits(output_limit: Option<u32>, context: Option<u32>) -> u32`（Lead 修正後的公式）：
     - 有 output_limit：有 context 時回 `min(output_limit, context)`，沒有 context 時回 output_limit；
     - 只有 context：回 `min(32000, context / 2)`；
     - 都沒有：回 `DEFAULT_MAX_TOKENS`（32000）。
2. `anthropic.rs`：
   - 新增欄位 `cc_max_tokens_env: bool`，`with_timeouts` 設 `true`；
   - 新增 builder `pub fn without_cc_max_tokens_env(mut self) -> Self`，把它設成 `false`；
   - 請求 body 依欄位選 `resolve_max_tokens` 或 `resolve_max_tokens_ommd_only`。
   - **陷阱**：`fn with_model` 的結構字面值也要補這個欄位，否則編譯失敗（E0063）。
3. `critique.rs`：在 `.with_default_max_tokens(CRITIQUE_MAX_TOKENS)` 後接 `.without_cc_max_tokens_env()`，並更新 :45-46 的註解。
4. 單元測試放 `$WT/crates/oh-my-moda-model/src/max_tokens/tests.rs`，`max_tokens.rs` 檔尾只加兩行 `#[cfg(test)]` 與 `mod tests;`（**這兩行一定要有，否則測試不會被編譯**）。只測純函式，不要在測試裡設環境變數：
   - `default_from_limits`：(Some(8192), None)→8192；(None, Some(8000))→4000；(Some(8192), Some(16000))→8192；(Some(64000), Some(16000))→16000；(None, Some(100000))→32000；(None, None)→32000。
   - `pick_max_tokens`：(Some("100"), Some("200"), 5)→100；(None, Some("200"), 5)→200；(Some("0"), Some("abc"), 5)→5；(Some(" 7 "), None, 5)→7；(None, None, 16384)→16384。

**不在本試跑：** 抓模型清單與快取（`model_limits.rs`），以及把 `default_from_limits` 接進主迴圈。不要改 `$WT/crates/oh-my-moda-cli/src/max_tokens.rs`，也不要改既有測試檔 `tests/d060_max_tokens.rs`。

## 注意
- crate 內部測試用 `super::` 或 `crate::max_tokens::`，不用 `oh_my_moda_model::`。
- 不要發明新 API；只新增上面列出的函式與欄位。

## Steps
1. Read `$WT/crates/oh-my-moda-model/src/max_tokens.rs`、`$WT/crates/oh-my-moda-model/src/anthropic.rs` 第 1-10、210-285、410-425、455-472 行，以及 `$WT/crates/oh-my-moda-cli/src/commands/auto_mode/critique.rs` 第 40-62 行。證據：貼行號。
2. Edit／Write 實作範圍 1～4。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd diff --stat` 與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd status --short`（新檔要出現）。
3. Bash：`cd $WT && timeout 600 cargo check -p oh-my-moda-model -p oh-my-moda-cli --tests 2>&1 | tail -30`。最多跑 2 次；第 2 次仍失敗就停下，在 Reply 貼錯誤。**禁止 cargo test、cargo build、cargo clippy。**
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd 2>&1 | tail -5`。證據：末行。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd add -A oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd commit -m "D-060: max_tokens 預設依模型上限的純函式、critique 不讀 CLAUDE_CODE_MAX_OUTPUT_TOKENS（試跑）"`。證據：commit hash。
6. 在本檔 `## Reply` 寫結果（commit、cargo check 末行、lint 末行）。

## 不要做
- 不開 PR、不跑 task_pr.py、不改 backlog、不 push、不 fetch、不 git stash。
- 不 cargo test／build／clippy。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
