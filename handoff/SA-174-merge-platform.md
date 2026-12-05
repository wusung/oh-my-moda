# SA-174 合併單：REQ-174 fallbackModel 備援模型鏈

**Task ID:** SA-174（swe-1078）
**From:** swe-1078 → **To:** platform（批次整合 `scripts/integrate.sh`）
**Date:** 2026-12-05
**分支:** `SA-174-fallback-model`
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model`（基於 develop `26b9ee9`）
**cargo 根目錄:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model/oh-my-moda`
**Commit:** `bf87d40925ed36296770ea8ff687fadedab0240f`（`bf87d40`）

## git log --oneline develop..HEAD

```
bf87d40 feat(model): REQ-174 fallbackModel 鏈（SA-174）
```

## cargo check --workspace（最後 5 行真實輸出）

```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
```

註：`cargo check --workspace --all-targets` 亦通過（exit 0、0 error）。本單依規定**未執行 `cargo build`／`cargo test`**；測試由 platform 批次執行。workspace 內既有 warnings（unused imports、manifest unused deps）為既有問題，未修改。

## 改了哪些檔與原因

| 檔案 | 變更 | 原因（對應 FR） |
|---|---|---|
| `oh-my-moda/crates/oh-my-moda-model/src/error.rs`（新增） | `HttpStatusError{host,status,snippet}`＋`http_status_of()`（downcast `HttpStatusError`→`status()`；再試 `reqwest::Error::status()`） | 讓 HTTP 5xx 可在呼叫端分類（FR-174-04）；Display 與舊字串逐字一致，非 5xx 路徑行為不變 |
| `oh-my-moda/crates/oh-my-moda-model/src/lib.rs` | 匯出 `error` 模組、`HttpStatusError`、`http_status_of` | 供 agent crate 使用 |
| `oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs` | 非 2xx 回傳 `HttpStatusError`（取代 `anyhow!` 字串）；`impl Model` 增 `with_model`/`model_name` | 5xx 分類＋fallback 切模型（FR-174-05/06） |
| `oh-my-moda/crates/oh-my-moda-model/src/moda.rs` | `ModaModel` 增 `model` 欄位（預設 `"moda"`），payload `model` 改用 `self.model`；`with_model`/`model_name`（共享 client/endpoint/api_key） | 同上 |
| `oh-my-moda/crates/oh-my-moda-model/src/traits.rs` | `Model` trait 增預設方法 `with_model(_)->Option<Arc<dyn Model>>`、`model_name(_)->Option<String>`（預設 `None`／不支援） | fallback 鏈切換點；預設 None＝該實作不參與切換（不 panic） |
| `oh-my-moda/crates/oh-my-moda-config/src/settings.rs` | `Settings.fallback_model: Option<Vec<String>>`（`#[serde(skip)]`）；`FallbackParse`；解析：移除非字串/空字串（各一警告）→去重→上限 3＋一警告→全無效視為未設；`"default"`（大小寫敏感）展開為 `Settings::model_name()`；`merge_and_validate` 新增 managed 勝出（整體取代、非拼接）語意與 fallback 警告聚合；CLI 用 `parse_fallback_model_flag`；12 個新測試 | FR-174-01/02/03/04/05；AC-174-08/09/13/14/16 |
| `oh-my-moda-cli/src/main.rs` | 新增 `--fallback-model a,b,c` 旗標（逗號分隔、trim、規則同 settings；全無效則回退 settings 鏈）；`load_settings` 增第三參數 `Option<&str>` | FR-174-05；AC-174-10 |
| `oh-my-moda-agent/src/loop_.rs` | `TurnFallback`（turn 範圍黏著狀態）、`format_fallback_notice`、`primary_model_name`、`generate_once`（含 event sink 路徑）、`generate_with_fallback`（僅 5xx 切換；黏著；耗盡報錯含 primary＋已試模型＋狀態、不含 body）；`run()`/`run_streaming()` 兩處接入；12 個新測試（AC-174-01/02/03/04/05/06/07/11＋sticky＋notice 格式） | FR-174-06～11、FR-174-14；AC-174-01～07/11 |

## FR-174-13 說明（不實作）

**FR-174-13 由 FR-175-10（SA-175）承接；交叉驗收 FR-174-13 ↔ FR-175-10；本單未實作 allowlist 過濾邏輯。** REQ-175 檔案、backlog、REQ 文件均未修改。

## 驗收條件（REQ-174 AC 原文）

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

## 單元測試涵蓋對應（`cargo test` 由 platform 批次執行）

- loop_.rs（ScriptedModel mock transport，非 HTTP）：AC-174-01/02/03/04/05/06/07/11、turn 內黏著（FR-174-07）、notice 格式（FR-174-09）、耗盡錯誤不含 body（SECRET-BODY 哨兵字串斷言）。
- settings.rs：FR-174-01/02 解析矩陣（非陣列／空字串／非字串／去重／上限 3）、全無效＝未設、空陣列＝未設、`default` 展開（AC-174-09）、managed 勝出／managed 缺鍵時 file 生效／managed 無效時 file 生效（AC-174-13/16）、CLI 旗標解析（AC-174-10）。
- AC-174-12（stdout 純 JSON）與 AC-174-15（subagent 實路徑）需 e2e，未在單元測試涵蓋。

## 已知偏差／詮釋（需 Lead 知悉，必要時裁決）

1. **notice 不經 `warning_lines()`**：FR-174-09 要求固定單行格式 `notice: model-fallback …`；`warning_lines()` 會強制加 `warning: ` 前綴且為啟動期聚合輸出，無法承載 turn 內動態事件。改以 `eprintln!` 直接輸出該行（仍為 stderr、無 ANSI、無機密）。
2. **managed 鍵存在但值非法（非陣列／全無效／空陣列）→ 視為未設 → file 層生效**：依 FR-174-01「非陣列值＝視為未設」一致延伸；managed 「鍵存在但形狀錯誤」不會硬擋 file 層。若 PM/Lead 認為應反向（managed 鍵存在即無條件整體取代、錯誤鏈直接生效為未設且不下放 file），請裁決。
3. **`"default"` 展開基準**：對合併後 `Settings::model_name()` 展開（FR-174-03 字面）。注意：CLI `--model` 覆寫不改寫 `settings.model.name`，故 `--model foo --fallback-model default` 時鏈內 `default` 展開為 settings 的 model_name()，而 notice 的 `from=` 與 primary 候選為實際 `--model` 值。如需改為「對實際 primary 展開」，請 Lead 裁決。
4. **鏈耗盡錯誤訊息**：`all fallback models exhausted (<name>: HTTP <status>, …)`，列出 **本 turn 內** 所有失敗（含先前 iteration 的失敗），不含 body；exit code 走既有錯誤路徑（與現行一致）。
5. **`--output-format json` stdout 隔離**：`run()` 正常路徑未改動，fallback notice 只走 stderr；未新增 stdout 輸出點。AC-174-12 仍建議 platform 批次 e2e 覆核。
6. **subagent**（FR-174-15）：subagent 走同一 `AgenticLoop::generate_with_fallback`，共用 `Settings.fallback_model`（clone）；主 session 的 primary 不受影響。AC-174-15 的 live e2e 未在本單執行。
7. **5xx 含 501/505/529**：採 `(500..=599).contains()` 判定，含 501/505/529。401/402/403/429/其他 4xx/transport/200+JSON parse fail 一律不觸發（後者在 parse 階段失敗，其 error chain 無 `HttpStatusError`/`reqwest::Error::status()`，自動歸類為不觸發）。
8. **未實作**：FR-174-13（allowlist 交叉驗收）依指示移交 FR-175-10。

## 未做事項

- 未改 REQ／backlog／REQ-175 檔案；未合入 develop/main；未 push；未刪除 worktree／分支；未部署。
- 未執行 `cargo build`／`cargo test`（依 handoff 由 platform 批次執行）。
