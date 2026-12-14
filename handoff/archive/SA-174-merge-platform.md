# SA-174 合併單：REQ-174 fallbackModel 備援模型鏈

**Task ID:** SA-174（swe-1078）
**From:** swe-1078 → **To:** platform（批次整合 `scripts/integrate.sh`）
**Date:** 2026-12-05（第二版：BATCH-20261205-2123 FAIL 後修正）
**分支:** `SA-174-fallback-model`
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model`
**cargo 根目錄:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model/oh-my-moda`
**Commits（`git log --oneline develop..HEAD`，develop = `9a30901`，merge-base = `9a30901`，分支已基於最新 develop，無需再 rebase）:**

```
921aef9 test(model): SA-174 修正 fallback_model_default_expands_to_model_name fixture
d29a9d9 feat(model): SA-174 FR-174-13/FR-175-10 — filter_fallback_chain 接線三處鏈解析點
b2a6b1d feat(model): REQ-174 fallbackModel 鏈（SA-174）
```

## 狀態：FAIL 修正完成，待批次重驗

第一版批次（BATCH-20261205-2123）結果：D-016 成功、本分支 merge 成功但 `cargo test --workspace --no-fail-fast` **1 failed / 135 passed**，未合入 develop：

```
test settings::tests::fallback_model_default_expands_to_model_name ... FAILED
assertion `left == right` failed
  left: Some(["NVIDIA-Nemotron-3-Super-120B-A12B", "other"])
 right: Some(["primary-x", "other"])
test result: FAILED. 135 passed; 1 failed
```

**根因（platform 判定，已覆核）**：測試 fixture `{"model": {"name": "primary-x"}}` 缺 `endpoint`／`api_key`，不符合 `ModelSettings` object 形式必要欄位 → section 解析失敗 → SA-153 per-section 隔離使 `settings.model` 退回 Default → `model_name()` 落到 `ANTHROPIC_MODEL` 環境變數／內建 `"moda"`，確定性失敗。

**本次修正（`921aef9`）**：

1. `fallback_model_default_expands_to_model_name` fixture 補齊必要欄位：`{"model": {"name": "primary-x", "endpoint": "http://localhost:1", "api_key": "test-key"}, "fallbackModel": ["default", "other"]}`。
2. `load_isolated` 比照 `load_policy_isolated`，load 期間一併清除 `ANTHROPIC_MODEL`、`ANTHROPIC_DEFAULT_OPUS_MODEL`、`ANTHROPIC_DEFAULT_SONNET_MODEL`、`ANTHROPIC_DEFAULT_HAIKU_MODEL`（原即還原），消除環境分歧（本機設了 `ANTHROPIC_MODEL` 與 CI 行為不一致的根源）。經檢查 `load_isolated` 各呼叫點（settings.rs:1516/1574/1887/1907/1927/1938/1946/2570 等）皆不依賴 load 期間的 ANTHROPIC_* 環境值，變更安全；`alias_opus_resolves_via_from_file` 等需 env 的測試為自帶 env 注入、未走 `load_isolated`，不受影響。

**`cargo check --workspace` 真實輸出（修正後，exit 0）：**

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s
```

（僅既有 warnings：unused imports／manifest unused deps；無 error。）

**未執行 `cargo test`**：依流程由 platform 批次重驗；請以 `env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL` 執行。

## FR-174-13／FR-175-10 接線內容（`d29a9d9`）

`filter_fallback_chain`（`oh-my-moda-config::model_policy`，FR-175-10 提供）接於三處鏈解析點：

1. `parse_fallback_model_flag(raw, primary, policy: &ModelPolicy)`（簽名新增第三參數 `&ModelPolicy`）：`expand_fallback_defaults` 之後依政策過濾；移除數 > 0 → 附一行警告 `fallbackModel：N 個條目被模型政策移除` 至回傳 warnings（呼叫端以 `warning: {w}` 印至 stderr）；全部移除 → 回傳 `(None, warnings)`（視同未指定，settings 鏈生效）。
2. `merge_and_validate`（file/managed 鏈，即 `load_with_report` 路徑）：policy 裁決完成後、warnings 聚合前，對 `settings.fallback_model` 過濾；移除數 > 0 → 一行警告併入 `merged_warnings`（fallback 解析警告在前、policy 警告在後，順序不變）；空鏈 → `fallback_model = None`（視同未設）。
3. `load_settings`（CLI `--fallback-model` 路徑）：經 `parse_fallback_model_flag(raw, &primary, &settings.model_policy)` 帶入政策（同 #1）。
4. 防禦性：`loop_.rs generate_with_fallback` 於使用點再過濾一次（防非 load_settings 路徑建構的 Settings，如測試）；`removed > 0` → `eprintln!("warning: fallbackModel：{removed} 個條目被模型政策移除")`；過濾後空鏈 → 視同未設（無候選，原 5xx 行為不變）。

冪等性：settings 鏈已於載入時過濾，loop_ 層再過濾 `removed == 0`，不會重複警告。

## 改了哪些檔與原因

| 檔案 | 變更 | 原因（對應 FR） |
|---|---|---|
| `oh-my-moda/crates/oh-my-moda-model/src/error.rs`（新增） | `HttpStatusError{host,status,snippet}`＋`http_status_of()` | 5xx 分類（FR-174-04） |
| `oh-my-moda/crates/oh-my-moda-model/src/lib.rs` | 匯出 `error` 模組 | 供 agent crate 使用 |
| `oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs` | 非 2xx 回傳 `HttpStatusError`；`with_model`/`model_name` | 5xx 切換（FR-174-05/06） |
| `oh-my-moda/crates/oh-my-moda-model/src/moda.rs` | `ModaModel.model` 欄位；`with_model`/`model_name` | 同上 |
| `oh-my-moda/crates/oh-my-moda-model/src/traits.rs` | `Model::with_model`／`model_name` 預設方法 | 切換點 |
| `oh-my-moda/crates/oh-my-moda-config/src/settings.rs` | `Settings.fallback_model`（`#[serde(skip)]`）；`FallbackParse`；解析（非字串/空字串剔除、去重、上限 3、`default` 展開）；`merge_and_validate` managed 勝出整體取代；**FR-174-13：file/managed 鏈載入時依 `model_policy` 過濾**；`parse_fallback_model_flag` 增 `&ModelPolicy` 參數並過濾；warnings 聚合（fallback 先、policy 後）；`layer_ref` 改 4-tuple | FR-174-01/02/03/04/05、FR-174-13；AC-174-08/09/13/14/16 |
| `oh-my-moda-config/src/settings.rs`（測試） | 保留 SA-174 與 SA-175 雙方測試；`parse_fallback_model_flag` 呼叫點補 `&ModelPolicy::default()`；`load_isolated_with_managed` 與 `load_policy_isolated` 並存；**本輪：`load_isolated` 增列清除四個 ANTHROPIC_* 變數；`fallback_model_default_expands_to_model_name` fixture 補齊 `endpoint`/`api_key`** | 測試不犧牲任一方；BATCH-20261205-2123 FAIL 修正 |
| `oh-my-moda-cli/src/main.rs` | `--fallback-model` 旗標；`load_settings` 三參數化＋政策過濾（BOOT-1b `--model` 政策閘保留並存） | FR-174-05、FR-175-08(a) |
| `oh-my-moda-agent/src/loop_.rs` | `TurnFallback`、`generate_once`、`generate_with_fallback`（僅 5xx 切換、黏著、耗盡報錯）；**FR-174-13：使用點再過濾（removed>0 一行 stderr）** | FR-174-06～11、14、FR-174-13 |

## 衝突解決摘要（rebase onto `9a30901`）

- `main.rs`：BOOT-1b `if let Some(requested) = args.model` 區塊保留 SA-175 政策閘（`model_allowed`／`model_reject_message` → exit 1）＋ `validate_model_override`；SA-174 的 `fallback_model` 三參數傳遞並存於同一 `load_settings` 簽章。
- `settings.rs`：
  - `Settings` 結構：`model_policy_raw`／`model_policy`（SA-175）與 `fallback_model`（SA-174）並存；`Default` 同。
  - `merge_and_validate` 簽章改 4-tuple（`FallbackParse`）；`layer_ref` 同步；warnings 聚合＝fallback 解析警告在前、policy 裁決警告在後（兩側邏輯皆未刪減）。
  - REQ-175 政策裁決區塊（`m_denied`…`settings.model_policy = ModelPolicy{…}`）完整保留；其後插入 fallback 鏈政策過濾（上節 #2）。
  - 測試：SA-175 `load_policy_isolated` 與 SA-174 `load_isolated_with_managed` 並存；兩側測試皆保留；`ask_rules_are_merged_and_validated` 改 4-tuple 呼叫。
- 無語意刪除：雙方新增之測試、警告字串、fail-closed 閘門皆保留。

## 驗收條件（REQ-174 AC 原文，供 platform 對照）

- AC-174-01（基本切換）：mock server 對 primary 回 529、對 `chain[0]` 回 200 → turn 成功；stderr 含 `notice: model-fallback from=<primary> to=<chain0> reason=http_529`；mock 收到的請求依序為 primary → chain0。
- AC-174-02（依序嘗試）：chain[0] 亦回 529、chain[1] 回 200 → 請求序列 primary→chain0→chain1；通知僅一行（from=primary to=chain1）。
- AC-174-03（鏈耗盡）：chain 全部 5xx → turn 失敗；錯誤訊息列出 primary 與所有 chain 條目及各自 status；無 panic；exit code 非 0。
- AC-174-04（auth 不觸發）：primary 回 401 → 直接失敗，**不**嘗試 chain（mock 計數 chain 收到 0 請求）。
- AC-174-05（rate-limit 不觸發）：primary 回 429 → 直接失敗，chain 收到 0 請求。
- AC-174-06（transport 不觸發）：連線拒絕（mock 關閉埠）→ 直接失敗，chain 收到 0 請求。
- AC-174-07（未配置 = 現行）：未設 `fallbackModel`、無旗標 → 與現行行為一致（mock 計數：僅 1 次請求；stderr 無 `model-fallback`）。
- AC-174-08（去重與上限）：`["a","a","b","c","d"]` → 實際使用 ["a","b","c"]（d 被忽略且 stderr 有警告）；`["x"]` 重複 4 次 → 視為 ["x"]。
- AC-174-09（"default" 展開）：`["default"]` 且 `model_name()` 解析為 `moda` → fallback 目標為 `moda`（＝primary；驗證展開而非字面 "default"）。
- AC-174-10（CLI 覆寫）：settings 設 `["s1"]`，`--fallback-model s2,s3` → chain 為 [s2,s3]；stderr 無 s1。
- AC-174-11（turn 範圍）：第 1 turn primary 529 → fallback 成功；第 2 turn 的請求以 primary 發出（mock 斷言）。
- AC-174-12（通知與 stdout 隔離）：`--output-format json -p` 執行，stdout 為合法 JSON 且不含 `model-fallback`；通知僅見於 stderr；`rg` 檢查無機密樣式字串。
- AC-174-13（層序）：managed 與 file 同設 `fallbackModel` → managed 勝出（PM 2026-12-05 OQ-1 裁決）；僅設一層 → 該層生效。
- AC-174-14（無效條目）：`[123, "", "ok-model"]` → 忽略前兩項並警告，chain=["ok-model"]；全部無效（`[123]`）→ 視同未設且有警告。
- AC-174-15（subagent）：subagent 呼叫遇 529 → subagent 以 chain 重試成功；主 session 後續 turn 仍以 primary 發出。
- AC-174-16（整體取代非合併）：file 設 `["a"]`、managed 設 `["b","c"]` → 生效鏈為 ["b","c"]，無 a（managed 勝出，PM 2026-12-05 OQ-1 裁決）。
- FR-174-13／FR-175-10（交叉）：fallback 鏈中被 policy deny／清單外條目被剔除且 stderr 恰一行警告；全被剔除 → 視同未設（無 fallback 行為）。建議驗證：managed `availableModels: ["claude-opus-5"]` ＋ `fallbackModel: ["claude-opus-5", "gpt-x"]` → 鏈為 `["claude-opus-5"]`；全 deny → 未設。

## 已知偏差／詮釋（需 Lead 知悉，必要時裁決）

1. **notice 不經 `warning_lines()`**：FR-174-09 要求固定單行格式 `notice: model-fallback …`；改以 `eprintln!` 直接輸出（stderr、無 ANSI、無機密）。
2. **managed 鍵存在但值非法 → 視為未設 → file 層生效**：延伸 FR-174-01；若 Lead 認為 managed 鍵存在即應無條件整體取代（錯誤鏈＝未設且不下放），請裁決。
3. **`"default"` 展開基準**：對合併後 `Settings::model_name()` 展開；`--model` 覆寫不改寫 `settings.model.name`，故 `--model foo --fallback-model default` 時鏈內 `default` 展開為 settings 的 model_name()，而 `from=` 為實際 primary。
4. **耗盡錯誤訊息**列出本 turn 內所有失敗、不含 body；exit code 走既有錯誤路徑。
5. **`--output-format json` stdout 隔離**：fallback notice 只走 stderr；建議 platform 批次 e2e 覆核（AC-174-12）。
6. **subagent**：subagent 共用 `Settings.fallback_model`（clone）；AC-174-15 live e2e 未在本單執行。
7. **5xx 判定**：`(500..=599).contains()`，含 501/505/529。
8. **FR-174-13 已實作**（`d29a9d9`）。CLI 全被政策移除時：`parse_fallback_model_flag` 回 `None` → settings 鏈（已過濾）生效，與「視同未指定」契約一致；若需改為「CLI 全滅即完全無 fallback」，請 Lead 裁決。
9. **雙重過濾為冪等**：merge_and_validate 已過濾 settings 鏈，loop_ 使用點再過濾 removed=0、無重複警告。
10. **BATCH-20261205-2123 另有 2 個 `sa154_interactive_rendering` 失敗**（TTY/負載偶發，隔離重跑全綠；platform 已判非本任務責任），不在本修正範圍。

## 待 platform 執行

`cargo build --workspace` → `cargo test --workspace --no-fail-fast`（0 failed；注意 `env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL`）→ AC 抽驗（含 FR-174-13/FR-175-10 交叉項）→ 合入 develop。

## 未做事項

- 未執行 `cargo test`（由 platform 批次執行）。
- 未合入 main/develop；未 push；未刪除 worktree／分支；未部署。
- 救援 commit `12e7ab7`（「WIP: SA-174 rebase onto SA-175 pre-abort backup」）仍在本 repo 的 detached HEAD 殘留引用處，不在本分支、不得合併或 cherry-pick；僅供比對參考。
