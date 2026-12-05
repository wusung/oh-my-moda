# QA 自審：BOOT-1b ommd 模型可選

對照交接單 `handoff/BOOT-1b-swe-1056.md`（含 `handoff/BOOT-model-pm.md`：使用者 2026-12-05「支援 moda 提供的 model，都可以選擇」）逐項核對。證據為指令真實輸出或 `path:line`。

## 範圍（Scope 1–5）

| # | 項目 | 結果 | 證據 |
|---|------|------|------|
| 1 | 模型清單來源＝`GET {endpoint}/v1/models`（與聊天同一 base 與認證），解析 OpenAI 格式；不寫死 | ✅ | `anthropic.rs` `list_models()`（`models_url()` 處理 `/v1` 結尾 base）；mock 測試驗證；真實端點 smoke 印出 4 個模型（見 test-reports）；全倉 `rg "alpha-model"` 等僅出現在測試 |
| 2a | `--model <NAME>`：本次呼叫覆寫，優先級 `--model` > settings `model.name` > `ANTHROPIC_MODEL` > claude settings env > `moda` | ✅ | `build_model(settings, model_override)`；`async_main` 入口以 `args.model` 驗證；print 兩處與 interactive 均傳 `args.model.as_deref()`；`boot_model` 同步覆寫 |
| 2b | `--list-models`：逐行印 model id，exit 0 | ✅ | `async_main` 頂部 `list_models` 分支；測試 `list_models_prints_endpoint_models`；真實端點 smoke exit=0 |
| 2c | interactive `/model`：列出並標示目前；`/model <name>` 切換本 session 後續請求的模型 | ✅ | `interactive_loop` `/model` 分支（`main.rs`）：`* ` 標示當前、`Model switched to <name>`；切換後重建 `boot_model`；測試 `interactive_model_list_switch_and_use` 驗證後續請求 body 的 `model == "beta-model"` |
| 3a | `--model`/未知模型：exit≠0、訊息含可用清單、不 panic、不送出 messages 請求 | ✅ | `validate_model_override`：驗證失敗 eprintln 清單 + exit(1)；測試 `print_with_unknown_model_fails_with_available_list`（含「未發出 /v1/messages」斷言）；真實端點 smoke exit=1 |
| 3b | `/v1/models` 取不到：`--model`／`--list-models` 明確錯誤 exit 1（含原因）；`/model` 印錯不切換 | ✅ | 測試 `list_models_unreachable_endpoint_exits_nonzero`、`model_flag_unreachable_endpoint_exits_nonzero`、`interactive_model_fetch_failure_keeps_current_model`（500 回應→不切換且後續請求仍用 `moda`） |
| 4 | 未指定時行為不變（預設 `moda` + 既有 fallback 鏈） | ✅ | `build_model(…, None)` 路徑與 BOOT-1 相同；未帶旗標時 `boot_model` 與 print 路徑皆 `args.model == None`；既有 `boot1_model.rs` 3 測試全綠；220 passed |
| 5 | 不 panic；錯誤訊息僅含 host、無 token | ✅ | 所有新錯誤訊息只含 `self.host()`（`reqwest::Url::host_str`）；測試斷言無 `panic`；reqwest 錯誤字串含 URL path 但無 header/token |

## Acceptance Criteria（PM 將以已部署執行檔實測）

| AC | 結果 | 證據 |
|----|------|------|
| 1. `--list-models` 輸出來自端點非寫死 | ✅ | 真實端點輸出 4 個實際可用模型（可隨端點增刪而變動）；mock 測試驗證逐行輸出 |
| 2. `--print --model <清單中模型>` 1+1=? 得 `2` | ✅ | `gemma-4-31B-it` → `2`；mock 測試 `print_with_each_listed_model_succeeds`（alpha/beta） |
| 3. 換另一模型同樣成功 | ✅ | `gpt-oss-120b` → `2`；mock 測試同一測試案例覆蓋兩個模型 |
| 4. `--print --model <不存在>` exit≠0 且 stderr 含可用清單 | ✅ | `no-such-model-xyz` → exit 1，stderr 列出全部 4 個可用模型；mock 測試 `print_with_unknown_model_fails_with_available_list` |
| 5. interactive `/model` 可列出、`/model <name>` 可切換且後續回答用新模型 | ✅ | piped stdin smoke：列出→`*`標示→切 `gemma-4-31B-it`→後續問題回答 `2`；mock 測試捕獲 `model` 欄位驗證切換生效 |
| 6. `cargo test --workspace` 全綠；新測試以假端點涵蓋 1/4/5；無真實網路 | ✅ | 一般環境 220/0、乾淨環境 220/0；新測試 `boot1b_model.rs` 7 個全走 TcpListener mock |

## 非範圍核對

| 禁止項 | 結果 |
|--------|------|
| 不改 BOOT-2/3/4 | ✅ 未觸碰 tool loop / hooks / ModaModel |
| 不改 SA-056 / SA-047 行為 | ✅ session 邏輯未動；`name_validation.rs` 淨 diff 僅註解（develop 已先一步由 INTEGRATE-fix-6b380ba 以相同手法 mock 化，本分支 rebase 消解重複修改） |
| 不新增模型端點以外功能 | ✅ 僅 `list_models` + `--model`/`--list-models`/`/model` |
| 不改 README | ✅ |
| 資料外洩 | ✅ 未讀 `~/.config/litellm-moda/master_key`；commit 與報告無 token；mock 用 `test-fake-token` |

## 全倉檢查

- `rg -n '"--print"' crates/oh-my-moda-cli/tests/`：`name_validation.rs` 屬同類隱患；develop 已由 INTEGRATE-fix-6b380ba 以相同手法修正（本分支 rebase 時消解重複）；其餘已遷移或不需遷移（見 BOOT-1/INTEGRATE-fix 報告）。
- grep `BOOT-1b` 範圍：僅 `main.rs`、`anthropic.rs`、`boot1b_model.rs`、兩份報告。
- 已知 pre-existing 警告（未動）：`main.rs:81` unused `instance::*` 等，與本任務無關。

## 整合注意

- 乾淨環境全套 220/0；一般環境 220/0（含 flaky 觀察：`skills::tests::execute_skill_timeout` 本次未再失敗）。
- develop 基底 213；本次淨增 7 = 220。
