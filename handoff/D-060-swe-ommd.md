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

### 第一階段（Steps 1-6）
**commit:** `ba89de5f2`
**變更：** 4 files changed, 102 insertions(+), 8 deletions(-)

- `crates/oh-my-moda-model/src/max_tokens.rs`：新增 `pick_max_tokens`、`resolve_max_tokens_ommd_only`、`default_from_limits`；`resolve_max_tokens` 改呼叫 `pick_max_tokens`（行為不變）。
- `crates/oh-my-moda-model/src/max_tokens/tests.rs`：新測試檔（純函式，不設環境變數），涵蓋 `default_from_limits` 6 組與 `pick_max_tokens` 5 組測試。
- `crates/oh-my-moda-model/src/anthropic.rs`：新增 `cc_max_tokens_env: bool` 欄位（`with_timeouts` 設 `true`），新增 `without_cc_max_tokens_env()` builder，請求體依欄位選 `resolve_max_tokens` 或 `resolve_max_tokens_ommd_only`，`with_model` 結構字面值已補該欄位。
- `crates/oh-my-moda-cli/src/commands/auto_mode/critique.rs`：`.with_default_max_tokens(CRITIQUE_MAX_TOKENS)` 後接 `.without_cc_max_tokens_env()`，並更新註解。

**cargo check 末行（無錯誤）：**
```
Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 20s
```
（63 warnings 為舊有，非本次新增）

**module_lint 末行：**
```
MODULE-LINT OK 453
```

### 第二階段（Steps 7-12）
**commit:** `d1ad077c7`
**變更：** 3 files changed, 160 insertions(+)

- `crates/oh-my-moda-model/src/lib.rs`：加一行 `pub mod model_limits;`（字母序在 `max_tokens` 與 `moda` 之間）。
- `crates/oh-my-moda-model/src/model_limits.rs`：新增 `ModelLimits` struct、`limits_from_models_json` 解析函式、`default_max_tokens()` 委派 `default_from_limits`。
- `crates/oh-my-moda-model/src/model_limits/tests.rs`：純函式測試，覆蓋 9 組情境（見 handoff 範圍第 3 點）。

**cargo check 末行（無錯誤）：**
```
Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.91s
```

**module_lint 末行：**
```
MODULE-LINT OK 455
```

### 共同
試跑性質：不開 PR、不改 backlog、不 push、不通知 lead／platform。未執行 `cargo test`/`build`/`clippy`（依 handoff 禁止）。正式 Redo 由 swe-20262003 處理。

### 第三階段（Steps 13-18）
**commit:** `9f5bb6b1e`
**變更：** 3 files changed, 114 insertions(+), 2 deletions(-)

- `crates/oh-my-moda-model/src/model_limits.rs`：新增 `cached_models_json(client, url, api_key)` 程序內快取（連失敗結果 `None` 也快取，同一 url 只抓一次）；逾時 5 秒，不在持有 Mutex guard 時 `.await`，逾時/連線錯誤/非 2xx/JSON 解析失敗皆回 `None`，不印東西、不記錄金鑰。
- `crates/oh-my-moda-model/src/anthropic.rs`：新欄位 `use_model_limits: bool`（`with_timeouts` 設 `true`；`with_default_max_tokens` 設 `false`；`with_model` 複製欄位）；新私有 async 方法 `default_max_tokens_for_request(&self, api_key)`（`use_model_limits` false 時回 `default_max_tokens`；否則快取抓 JSON，有結果時回 `limits_from_models_json(...).default_max_tokens()`，無時回 `default_max_tokens`）；`generate_with_events` 組 payload 前先 `let default = self.default_max_tokens_for_request(&api_key).await;`，兩個 resolve 函式改傳 `default`；新增 `use crate::model_limits::{cached_models_json, limits_from_models_json};` import。
- `crates/oh-my-moda-model/src/model_limits/tests.rs`：新增 `#[tokio::test] cached_models_json_connection_failure_returns_none_and_caches`（連不上的 url 第一次、第二次都回 None）。

**cargo check 末行（無錯誤）：**
```
Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.26s
```

**module_lint 末行：**
```
MODULE-LINT OK 455
```

### 陷阱分析（Reply 回答，未改測試）

(1) stub 收到 `GET /v1/models` 時會怎樣：
`sa039`、`sa012`、`sa133` 的 `start_sse_mock` 用同一個腳本隊列與 `idx` 計數器。每個連線（含 `GET /v1/models`）都會：把 request body 推入 `requests`、`responses.get(idx)` 取腳本、`idx += 1`、依 body 是否含 `"stream":true` 回 `sse` 或 `json`。`GET /v1/models` 不含 `stream: true`，會被當作普通 JSON 要求，吃掉一個腳本回應並回 `scripted.json`（一個完整 Messages 回應），而不是 404 或空回應。

(2) 哪些測試可能因此失敗：
`sa133_unchecked_action.rs`（主模型 tool_use → 分類器 → 主模型收尾，腳本 3 筆）與 `sa039_forward_subagent_text.rs`（3 筆腳本）、`sa012_output_format.rs`（請求順序嚴格）。一旦每次 `generate_with_events` 前多發一次 `GET /v1/models`，mock 會吃掉第一個腳本回應，導致主模型拿到錯誤的 SSE/JSON 腳本，請求順序與預期不符，測試可能失敗（例如 `sa133` 的主模型本該拿到 `sse_tool_use`，卻拿到分類器的腳本；或 `requests.len()` 與預期不符）。

(3) 建議的處理方式：
**只分析，不改測試。** 建議由正式 Redo 的 PR 在合併前，以 `cargo test` 跑全套 `crates/oh-my-moda-cli/tests/` 與 crate 內部測試，確認哪些 stub 被多出來的 GET 影響；若失敗，由 Lead 裁決是改 stub 腳本（在開頭加一筆回應 /v1/models）還是改 `cached_models_json` 快取策略（例如只在非 mock 環境抓、或讓測試可注入 fake）。本試跑不跑 `cargo test`（依 handoff 禁止），故不做任何測試檔異動。

## 第二階段（OMMD-WATCH 2026-12-20 追加）：解析模型清單的上限（Lead 裁決 (a) 的解析部分）

同一 worktree、同一分支，接在 ba89de5f2 之後。

### 背景
- `$WT/crates/oh-my-moda-model/src/anthropic.rs` `list_models`（約 :321-365）以 `GET {endpoint}/v1/models` 取 `{"data":[{"id":...}, ...]}`，只回 id 清單。Lead 裁決：不改它的簽名，另開函式。
- 本階段只做**解析**，不做抓取、快取與逾時。

### 範圍
1. 新檔 `$WT/crates/oh-my-moda-model/src/model_limits.rs`，在 `$WT/crates/oh-my-moda-model/src/lib.rs` 的 `pub mod` 清單依字母序加一行 `pub mod model_limits;`，位置在 `pub mod max_tokens;` 與 `pub mod moda;` 之間。
2. 內容：
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct ModelLimits { pub output: Option<u32>, pub context: Option<u32> }`
   - `pub fn limits_from_models_json(json: &serde_json::Value, model_id: &str) -> ModelLimits`：在 `json["data"]` 陣列找 `id == model_id` 的那筆，取：
     - `output`：`max_output_tokens` 優先，沒有再取 `max_tokens`；
     - `context`：`context_window` 優先，沒有再取 `max_input_tokens`。
     - 欄位必須是 ≥1 的整數才採用（`as_u64`，0 或非整數視為沒有；超過 u32 上限也視為沒有）。找不到該 id、沒有 `data` 陣列都回 `ModelLimits::default()`。
   - `impl ModelLimits { pub fn default_max_tokens(&self) -> u32 { crate::max_tokens::default_from_limits(self.output, self.context) } }`
3. 測試放 `$WT/crates/oh-my-moda-model/src/model_limits/tests.rs`，`model_limits.rs` 檔尾加 `#[cfg(test)]` 與 `mod tests;` 兩行。用 `serde_json::json!` 建資料，至少覆蓋：
   - 只有 `max_tokens: 8192` → output Some(8192)、`default_max_tokens()` 8192；
   - `max_output_tokens: 4096` 與 `max_tokens: 8192` 同時存在 → output 4096；
   - 只有 `context_window: 8000` → context Some(8000)、`default_max_tokens()` 4000；
   - `context_window: 16000` 與 `max_input_tokens: 9000` 同時存在 → context 16000；
   - `max_tokens: 0` → output None；
   - 找不到 id、沒有 data → default，`default_max_tokens()` 32000；
   - 清單有兩筆模型時取對的那筆。
4. 不要接進主迴圈，不要改 `list_models`，不要做網路請求。

### Steps（第二階段）
7. Read `$WT/crates/oh-my-moda-model/src/lib.rs` 與 `anthropic.rs` 第 316-370 行。證據：貼行號。
8. Write 新檔兩個、Edit `lib.rs` 一行。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd status --short`。
9. Bash：`cd $WT && timeout 600 cargo check -p oh-my-moda-model --tests 2>&1 | tail -30`（最多 2 次；禁止 cargo test／build／clippy）。
10. Bash：module_lint（同 Step 4）。
11. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd add -A oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd commit -m "D-060: model_limits 解析模型清單的輸出上限與 context（試跑）"`。
12. 在 `## Reply` 寫兩個階段的結果（兩個 commit、cargo check 末行、lint 末行）。

（第二階段 commit d1ad077c7，OMMD-WATCH 審查通過；cargo check -p oh-my-moda-model --tests Finished、lint OK 455。）

## 第三階段（OMMD-WATCH 2026-12-20 追加）：抓清單、快取，接進 anthropic 路徑（Lead 裁決 (a)(b) 的 anthropic 部分）

同一 worktree、同一分支，接在 d1ad077c7 之後。**moda 路徑（moda.rs）不在本階段。**

### 背景（OMMD-WATCH 以 d1ad077c7 核對）
- `$WT/crates/oh-my-moda-model/src/anthropic.rs`：
  - `generate_with_events`（:418 起，async）在 :427-436 組 payload，`max_tokens` 依 `cc_max_tokens_env` 選 `resolve_max_tokens(self.default_max_tokens)` 或 `resolve_max_tokens_ommd_only(...)`；
  - `list_models`（:321 起）示範了 GET `/v1/models` 的寫法：`self.models_url()`、header `x-api-key` 與 `anthropic-version: 2023-06-01`；
  - `get_api_key`（:375）；`with_default_max_tokens`（:279）；`with_model` 結構字面值（約 :475-485）。
  - 檔案 591 行，上限 800。
- Lead 裁決：程序內只抓一次並快取；逾時 5 秒；失敗就當作清單沒有上限；使用者明確設定（`--max-tokens`／env）時照設定。critique 不套用清單。

### 範圍
1. `model_limits.rs` 新增：
   - `pub async fn cached_models_json(client: &reqwest::Client, url: &str, api_key: &str) -> Option<serde_json::Value>`：
     - 以 `std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, Option<serde_json::Value>>>>` 依 url 快取，**連失敗結果（None）也快取**，同一 url 只抓一次；
     - **不得在持有 Mutex guard 時 `.await`**：先上鎖查表、clone 結果、放鎖；沒有才發請求；拿到結果再上鎖寫入；
     - 請求用 `tokio::time::timeout(Duration::from_secs(5), ...)`，header 與 `list_models` 相同；逾時、連線錯誤、非 2xx、JSON 解析失敗都回 None。不印任何東西、不記錄金鑰。
2. `anthropic.rs`：
   - 新欄位 `use_model_limits: bool`：`with_timeouts` 設 `true`；`with_default_max_tokens` 內同時設 `false`（呼叫端指定了固定預設，例如 critique，就不套用清單）；`with_model` 字面值要複製這個欄位。
   - 新私有 async 方法 `async fn default_max_tokens_for_request(&self, api_key: &str) -> u32`：`use_model_limits` 為 false 時回 `self.default_max_tokens`；否則 `cached_models_json(&self.client, &self.models_url(), api_key)`，有結果時回 `limits_from_models_json(&json, &self.model).default_max_tokens()`，沒有時回 `self.default_max_tokens`。
   - `generate_with_events` 在組 payload 前先 `let default = self.default_max_tokens_for_request(&api_key).await;`，兩個 resolve 函式改傳 `default`。env 優先序不變（resolve 函式本身處理）。
3. 測試加在 `$WT/crates/oh-my-moda-model/src/model_limits/tests.rs`：
   - `#[tokio::test]`：`cached_models_json` 對 `http://127.0.0.1:1/v1/models`（連不上）回 None，第二次呼叫也回 None。
   - 不要寫需要真的 HTTP 伺服器的測試。

### 陷阱（請在 Reply 回答，不要改這些測試）
- 現在每次 `generate_with_events` 前都可能多一個 `GET /v1/models`。crate `tests/` 與 `$WT/crates/oh-my-moda-cli/tests/` 有不少 stub 伺服器依**請求順序**回應腳本，例如 `$WT/crates/oh-my-moda-cli/tests/sa133_unchecked_action.rs` 的 `start_sse_mock(responses)`（:34 起）。多出來的 GET 可能吃掉一個腳本回應，讓測試失敗。
- 請用 `rg -n 'fn start_sse_mock|requests.len\(\)|requests.last\(\)' $WT/crates --type rust` 等方式找出受影響的 stub，讀其中 2 個的請求處理段，在 Reply 回答：(1) stub 收到 `GET /v1/models` 時會怎樣（會不會消耗腳本回應、回什麼）；(2) 哪些測試可能因此失敗；(3) 你建議的處理方式。**只分析，不改測試、不跑 cargo test。**

### Steps（第三階段）
13. Read `anthropic.rs` 第 270-300、316-392、418-445、470-490 行與 `model_limits.rs` 全檔。證據：貼行號。
14. Edit 實作範圍 1～3。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd diff --stat`。
15. Bash：`cd $WT && timeout 600 cargo check -p oh-my-moda-model -p oh-my-moda-cli --tests 2>&1 | tail -30`（最多 2 次；禁止 cargo test／build／clippy）。
16. Bash：module_lint（同 Step 4）。
17. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd add -A oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd commit -m "D-060: anthropic 路徑依模型清單上限決定 max_tokens 預設（試跑）"`。
18. 在 `## Reply` 的第二階段之後加「### 第三階段」：commit、cargo check 末行、lint 末行，以及陷阱的三個回答。

（第三階段修正 commit 8c60e423e，OMMD-WATCH 審查通過；cargo check -p model -p cli --tests Finished、lint OK 455。）

## 第四階段（OMMD-WATCH 2026-12-20 追加）：moda 路徑共用同一套（Lead 裁決「anthropic 與 moda 共用同一個函式」）

同一 worktree、同一分支，接在 8c60e423e 之後。

### 背景（OMMD-WATCH 以 8c60e423e 核對）
- `$WT/crates/oh-my-moda-model/src/moda.rs`（261 行）：
  - `generate`（:90 起）組 payload 時 `"max_tokens": resolve_max_tokens(DEFAULT_MAX_TOKENS)`（約 :113）；
  - 請求是 `POST {endpoint}/chat/completions`，認證 header 是 `Authorization: Bearer <key>`（:125-126），**不是** anthropic 的 `x-api-key`；
  - `self.endpoint` 本身已含 `/v1`（例：`https://api.moda.ai/v1`），所以模型清單網址是 `{endpoint}/models`；
  - `self.model` 是 `Option<String>`，`generate` 內已解出 `model: &str`；
  - `fn with_model`（:165）用結構字面值建構 `ModaModel`。
- `$WT/crates/oh-my-moda-model/src/model_limits.rs` 的 `cached_models_json(client, url, api_key)` 寫死 anthropic header。

### 範圍
1. `model_limits.rs`：
   - 新增 `pub async fn cached_models_json_with_headers(client: &reqwest::Client, url: &str, headers: &[(&str, String)]) -> Option<serde_json::Value>`，把現有的抓取與快取邏輯搬進來，header 改由參數逐一加入；
   - 原 `cached_models_json(client, url, api_key)` 改成一行委派：傳 `[("x-api-key", api_key.to_string()), ("anthropic-version", "2023-06-01".to_string())]`。簽名不變，anthropic.rs 不用改；
   - 快取鍵維持 url。
2. `moda.rs` 的 `generate`：在組 payload 前算
   `let default = match cached_models_json_with_headers(&self.client, &format!("{}/models", self.endpoint.trim_end_matches('/')), &[("Authorization", format!("Bearer {}", api_key))]).await { Some(json) => limits_from_models_json(&json, model).default_max_tokens(), None => DEFAULT_MAX_TOKENS };`
   再把 `resolve_max_tokens(DEFAULT_MAX_TOKENS)` 改成 `resolve_max_tokens(default)`，並更新 :110 附近的註解。若 `generate` 會因此超過 100 行，就把這段抽成 `impl ModaModel` 的私有 async 方法。
3. 測試加在 `model_limits/tests.rs`：`cached_models_json_with_headers` 對另一個連不上的網址（例如 `http://127.0.0.1:1/v1/moda-models`）回 None，並且 `MODELS_CACHE` 有這個鍵。**不要用和既有測試相同的網址**：快取是全程序共用的，網址相同會互相干擾。

### 陷阱
- 金鑰只能放進 header，不能出現在快取鍵、錯誤訊息或任何輸出裡。
- 不要改 `with_model`：`ModaModel` 這次沒有加欄位，字面值不用動。若你加了欄位，就要一起補。

### Steps（第四階段）
19. Read `moda.rs` 第 1-10、50-135、160-175 行，以及 `model_limits.rs` 全檔。證據：貼行號。
20. Edit 範圍 1～3。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd diff --stat`。
21. Bash：`cd $WT && timeout 600 cargo check -p oh-my-moda-model -p oh-my-moda-cli --tests 2>&1 | tail -30`（最多 2 次；禁止 cargo test／build／clippy）。
22. Bash：module_lint（同 Step 4）。
23. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd add -A oh-my-moda/crates && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-ommd commit -m "D-060: moda 路徑共用模型清單上限（試跑）"`。
24. 在 `## Reply` 加「### 第四階段」：commit、cargo check 末行、lint 末行。
