# QA 自審：BOOT-1 ommd 接上模型

對照交接單 `handoff/BOOT-1-swe-1056.md` 逐項核對。證據為指令真實輸出或 `path:line`。

## 範圍

| # | 項目 | 結果 | 證據 |
|---|------|------|------|
| 1 | `--print` 非 slash 輸入呼叫模型並印回答案 | ✅ | `main.rs` `--print` 分支改為 `build_model(...).generate(&text, None)`；AC-1 測試綠；真實端點 smoke 輸出 `2`（見 test-reports/BOOT-1.md） |
| 2a | 端點 fallback：settings → env → `~/.claude/settings.json`.env → 內建 `http://127.0.0.1:4000` | ✅ | `settings.rs` `model_endpoint()`／`model_endpoint_or_default()`；`DEFAULT_MODEL_ENDPOINT`；全倉 `rg "api.moda.ai"` 已無殘留（見下） |
| 2b | 認證 fallback：settings `model.api_key` → `ANTHROPIC_AUTH_TOKEN`／`ANTHROPIC_API_KEY` → claude settings env → `MODA_API_KEY` | ✅ | `settings.rs` `model_api_key()`；`anthropic.rs` `get_api_key()` 亦同鏈 |
| 2c | 模型名 fallback：settings `model.name` → env `ANTHROPIC_MODEL` → claude settings env → `moda` | ✅ | `settings.rs` `model_name()`；`mod tests::test_default_settings` 覆蓋 |
| 3 | 線格式擇一實作 | ✅ | 選 (a) Anthropic Messages API；探測狀態碼 400/400（model=probe）、200/200（真實 model）；`crates/oh-my-moda-model/src/anthropic.rs` |
| 3a | Anthropic 必填 `max_tokens` | ✅ | `anthropic.rs`：`"max_tokens": 4096` |
| 4a | `--print` 錯誤 → stderr `ommd: <訊息含端點 host、無 token>`、exit≠0、不 panic | ✅ | `main.rs` print 分支 `Err → eprintln!("ommd: {}", e); exit(1)`；`anthropic.rs` 錯誤訊息只含 host（`url::host_str`）；測試 `print_unreachable_endpoint_fails_cleanly` 綠；smoke 見報告 |
| 4b | `--interactive` 同類錯誤 → 印錯誤後回到提示字元續迴圈 | ✅ | `interactive_loop` 非 slash 分支：`Err(e) => eprintln!("ommd: {}", e)`，不 break/return，不 panic |
| 5 | 測試一律假端點，禁止真實網路 | ✅ | 新測試全走 `std::net::TcpListener` mock；既有整合測試經 `tests/common/mod.rs` mock 化；無任何測試連真實端點 |

## 禁止事項核對

| 禁止項 | 結果 | 證據 |
|--------|------|------|
| 不得讀取 `~/.config/litellm-moda/master_key` | ✅ 本次改動未讀取、未寫入、未引用 | 唯一既有命中為 `scripts/quota-watch.sh`（非本任務範圍，未觸碰） |
| 程式碼／測試／log／commit 不得含真實金鑰 | ✅ | 全 diff 僅 `test-fake-token` 佔位符；錯誤訊息不含 key material |
| 不得把真實端點寫進測試 | ✅ | 測試僅 `http://127.0.0.1:<port>` 與 `http://127.0.0.1:1` |
| 不動 `--session-id` 顯式路徑與 SA-056 session 持久化 | ✅ | diff 未觸碰 session 邏輯；`session_id.rs`、`session_no_persistence.rs` 僅加 mock env，全綠 |
| 不擴 scope 至 BOOT-2/3/4 | ✅ | 未動 tool loop／hooks／自舉；`ModaModel`、agent 路徑未改 |
| 不碰其他 swe／main tree（除 git 指令） | ✅ | 全程在 `/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-1-swe-1056` |

## 全倉 api.moda.ai 殘留檢查

`grep -rn "api.moda.ai"` 命中：
- `RESPONSE.md`、`docs/acceptance/SA-037.md`、`crates/oh-my-moda-model/src/moda.rs`（doc comment）、`crates/oh-my-moda-skills/src/lib.rs`（doc comment）、`crates/oh-my-moda-skills/examples/register_example.rs`（範例字串）——皆為歷史文件／文件註解／範例，非預設值、非執行路徑，本任務未改動。
- 所有**預設值／fallback** 已改為 `http://127.0.0.1:4000` 或走 `DEFAULT_MODEL_ENDPOINT`（`main.rs`、`startup.rs`、`remote_control.rs`、`oh-my-moda/main.rs`、`settings.rs`）。

## 測試證據

`cargo test --workspace --no-fail-fast` → exit 0，**passed: 201, failed: 0**。
一次性 flaky：`oh-my-moda-agent::skills::tests::execute_skill_timeout` 於首次完整跑失敗一次，重試 5 次 + `--no-fail-fast` 全綠；與本次改動無關（該 crate 未被觸碰）。詳見 `docs/test-reports/BOOT-1.md`。

## 已知限制

- `stream()` 未實作（規格明示不必）。
- Anthropic 錯誤 body 片段（≤200 字元）會帶入錯誤訊息；Anthropic 錯誤 body 不含 api_key，且訊息僅供除錯用；測試以假端點驗證不含 token。
- `~/.claude/settings.json` 的 `env` 讀取僅作 fallback，不寫回該檔。
