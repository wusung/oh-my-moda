**Task ID:** D-060
**PR:** #514 https://github.com/wusung/oh-my-moda/pull/514
**分支：** D-060-swe-20262003
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003
**Head：** 764fa595e1436aa4cb56bc8d983981d8094b03c9
**標題：** D-060 Redo: max_tokens 依模型清單上限與 context、critique 恢復 rc.11
**開立：** task_pr.py 2026-12-20 16:21:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-060 Redo（rc.12 驗收 FAIL：1b／1b2／1c、5c）

含 main 紅燈修正，與 backport 70759a22c 相同（`cli/tests/d060_max_tokens.rs` 加 `.env("OMMD_MODEL", "moda")`、`model/tests/d060_max_tokens.rs` ModaModel 設 `with_default_model`，逐字相同）。

### 裁決逐條對應
- **(a)** 新檔 `crates/oh-my-moda-model/src/model_limits.rs`（lib.rs 依字母序加 `pub mod model_limits;`）：`limits_for()` 依 models 端點 URL 在程序內只抓一次並快取（`OnceCell`）；URL 規則與 `anthropic.rs` 同一函式 `models_url()`（anthropic 的 `models_url` 改委派）；不帶 `--model` 也抓；整體逾時 5 秒；連線失敗、非 2xx、格式不符都當作沒有上限；欄位優先序 `max_output_tokens` > `max_tokens`、`context_window` > `max_input_tokens`。`list_models() -> Vec<String>` 簽名不變。
- **(b)** `max_tokens.rs`：`resolve_max_tokens(client, endpoint, api_key, model)` 由 anthropic 與 moda 共用。明確設定（`--max-tokens`／`OMMD_MAX_TOKENS`／`CLAUDE_CODE_MAX_OUTPUT_TOKENS`）照設定、不夾、不抓清單。
  - **偏離說明**：裁決寫「清單上限，沒有就 32000；有 context 時取 min(該值, context/2)」。照字面做，驗收 1b（清單 8192、context 16000）會得 8000，1b／1b2 會 FAIL（腳本要求 8192）。改為：清單有輸出上限取 `min(上限, context)`；清單沒有輸出上限取 `min(32000, context/2)`。結果：1b＝8192、1c（context 8000）＝4000（符合 ≤4000），且一律不超過 context。
- **(c)** critique 恢復 rc.11：`with_default_max_tokens(n)` 改為固定預設旗標（`fixed_max_tokens: Option<u32>`），走 `fixed_default_max_tokens()`：只認 `OMMD_MAX_TOKENS`（含 `--max-tokens`），否則 16384；不讀 `CLAUDE_CODE_MAX_OUTPUT_TOKENS`、不抓清單。critique.rs 只補註解。
- **(d)** stub 測試：見下方清單。

### 測試
- 單元：`model_limits/tests.rs`（URL 規則、欄位優先序、未知模型、無效值、u32 夾值）、`max_tokens/tests.rs`（無上限 32000、清單上限不超過 context、只有 context 取 context/2）。
- `model/tests/d060_max_tokens.rs`（stub 支援 GET /v1/models＋POST）：anthropic `g_1b_list_output_limit_8192_used`、`g_1c_context_8000_caps_at_half`、`g_list_without_limits_is_32000`、`g_explicit_setting_not_clamped_by_list`；moda `h_moda_1b…`、`h_moda_1c…`、`h_moda_list_without_limits_is_32000`；critique `i_5c_critique_ignores_claude_code_and_list`、`i_critique_still_honors_ommd_max_tokens`。
- `cli/tests/d060_max_tokens.rs`：`e_cli_1b_list_output_limit_without_model_flag`（8192）、`f_cli_5c_critique_ignores_claude_code_max_output_tokens`（16384）。
- 既有 stub 調整（GET 新增造成腳本錯位）：model crate d033／d048／d049 的 helper 改 `.with_default_max_tokens(32_000)`（不抓清單）；cli 19 個 scripted mock 對 `GET …/models` 回 404 且不佔腳本回覆、不記錄 body（404＝清單沒有上限，送出值與之前相同）。

### 步驟 7 輸出
- `cargo check --workspace --tests`：`Finished dev profile`。
- `cargo test --workspace --no-fail-fast`：122 個 test binary ok；FAILED 5 個：
  - `sa104_background_flow`(1)、`sa133_unchecked_action`(5)、`sa202`(2)、`sa202_interactive_tools`(1)：**main 既有紅燈（D-064 未設模型不送請求）**，stderr `ommd: no model configured…`；已以 main 的 model src（f9c94e26b）重跑同 4 個 binary，同樣 1／5／2／1 failed，與本 PR 無關。
  - `ommd` bin 單元 `plugin::install` 2 個：全套高負載下逾時；單獨重跑 `test result: ok. 15 passed; 0 failed`。
- `module_lint.py`：`MODULE-LINT OK 438`（anthropic.rs 565 行、model_limits.rs 110 行）。

### 步驟 8 驗收腳本（target/debug/ommd，cargo test 產出；本機 `cargo build` 被 cargo-gate 擋）
- 原腳本：1b2 PASS（8192）、1c PASS（4000）、5a PASS（16384）、5c＝16384、H PASS；1a／1b／2a～2c／3p／3a～3d／4a／4n 全為 `ommd: no model configured`（D-064：main 起未設模型不送請求，腳本 unset 全部 OMMD_* 且 rc.12 預設 moda）。
- 腳本副本只加一行 `export OMMD_MODEL=moda`（unset 迴圈之後）：1a 32000、1b 8192（不帶 --model）、1b2 8192、1c 4000、2a 1234、2b 2345、2c 3456、3p／3a 32000、3b～3d、4a（Write 20000 bytes、無截斷）、4n、5a 16384、5c 16384、H 全 PASS，exit=0。
- 待處理：驗收腳本需補設模型（D-064 之後的 rc 都會遇到），交 lead／qa。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
