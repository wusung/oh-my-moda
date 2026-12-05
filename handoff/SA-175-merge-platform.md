# SA-175 合併單：REQ-175 模型選擇治理

- **Task ID**：SA-175
- **分支**：`SA-175-model-allowlist`
- **Worktree**：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-175-model-allowlist`（cargo 根目錄：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-175-model-allowlist/oh-my-moda`）
- **Commit**：`45d671e` feat(config): REQ-175 模型選擇治理（SA-175）
- **日期**：2026-12-05
- **執行者**：swe-1079
- **對照規格**：`docs/requirements/sa/REQ-175-model-allowlist.md`（FR-175-01～15、AC-175-01～15）；PM 裁決 `handoff/SA-172-175-pm-ruling.md`（OQ-1～7）

## cargo check 最後 5 行（真實輸出）

```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
```

（`cargo check --workspace` 與 `cargo check --workspace --tests` 皆通過；僅既有 warning，無 error。依 handoff 規定未執行 `cargo build`／`cargo test`。）

## git log --oneline develop..HEAD

```
45d671e feat(config): REQ-175 模型選擇治理（SA-175）
```

## 改動清單與原因

| 檔案 | 變更 | 原因 |
|------|------|------|
| `oh-my-moda-config/src/model_policy.rs`（新增） | `ModelPolicy`／`MatchMode`／`DefaultResolution`；`entry_matches`（prefix／exact＋dated 例外＋家族別名三態）、`is_denied`（deny 優先）、`is_allowed`、`first_available`、`resolve_default`（FR-175-07）、`filter_fallback_chain`（FR-175-10）、`allowed_display`／`denied_display`（錯誤訊息用） | 純函式政策核心，NFR-175-01/04（純記憶體、決定性），載入時計算一次（FR-175-12） |
| `oh-my-moda-config/src/settings.rs` | 新增 `PolicyRaw`／`take_policy_keys`（四鍵自頂層 JSON 抽取，型別錯→`Err` 視同未設）；`merge_and_validate` 尾端新增四鍵裁決（OQ-1 層序：deniedModels／availableModelsMatch 僅 managed；enforce managed 勝出否則讀 file；availableModels managed 勝出、file 忽略＋警告；空陣列→視同未設＋警告；保留字過濾）；`Settings.model_policy` 快取欄位；`model_name()` 的 Default 路徑改走 `resolve_default`；新增 `model_allowed`／`model_reject_message`／`startup_model_error`；`load_with_report` 中計算 Default 改道警告（FR-175-07 notice）並併入 `warnings`；29 個 `req175_*` 單元測試＋`load_policy_isolated` 隔離環境 helper | 四鍵層序裁決（OQ-1）、Default 改道/拒絕（FR-175-07）、fail-closed 啟動守門（FR-175-05(d)／FR-175-08(a)）、警告管道（FR-175-13）、型別錯誤不 panic（FR-175-15） |
| `oh-my-moda-config/src/lib.rs` | `pub mod model_policy;` | 匯出政策模組 |
| `oh-my-moda-cli/src/main.rs` | (1) `load_settings()` 內 settings 建好後立即呼叫 `startup_model_error()`，Some → eprintln＋`exit(1)`（所有啟動路徑 fail-closed）；(2) `async_main` 進入點對 `--model` 先過 `model_allowed()` gate，不合規 → eprintln＋exit(1)；(3) `/model` 無參數：過濾後列出，全被過濾→明確訊息；`/model X`：先過 policy gate（不合規→eprintln＋維持現值），再打 endpoint，錯誤訊息中的可用清單同樣過濾 | FR-175-08（a)(b)、FR-175-09、FR-175-05(a)(b) |
| `oh-my-moda-agent/src/agent.rs` | `AgentTool::new()` → `AgentTool::with_settings(Arc::clone(&agent.settings))` | FR-175-11：注入 settings 到 subagent 工具 |
| `oh-my-moda-agent/src/tool/agent.rs` | `AgentTool` 增加 `settings: Option<Arc<Settings>>`；`with_settings()` 建構子；`validate_args` 中 model 參數追加政策閘（違規 → Err 含允許清單，拒絕 spawn） | FR-175-11／AC-175-11 |
| `oh-my-moda-agent/tests/tool/agent_validation_test.rs` | 新增 `test_validate_args_subagent_model_rejected_by_policy` | AC-175-11 單元測試 |

## 實作對應 REQ 的重點

- **FR-175-01/02（四鍵＋型別）**：四鍵由 `take_policy_keys` 自頂層 JSON 抽取；型別錯誤→`None＋一條警告`，不影響其他鍵、不 panic（FR-175-15）。`enforceAvailableModels` 預設 `false`。
- **FR-175-03（prefix）**：`M == E`，或 `M` 以 `E + "-"` 開頭且餘段 `[0-9a-z.-]+`；家族別名三態（字面／解析後／`claude-<family>-` 前綴）皆放行；ASCII 大小寫敏感。
- **FR-175-04（exact）**：`M == E`；或 `E` 末段為純數字時允許 `M == E + "-" + 8 位日期`；家族別名仍放行整族；保留字 `best`／`opusplan`／`default` 一律忽略。
- **FR-175-05（deniedModels）**：any-true-denies，deny 優先於 allow；(a) `/model` 清單過濾、(b) `/model X` 拒絕、(c) `--model`／`model.name`／env 啟動拒絕、(d) Default 不得解析為被 deny 模型（→ `startup_model_error()` 非 None → exit 1）、(e) fallback 鏈條目剔除（FR-175-10）。
- **FR-175-06（allow ∩ deny）**：deny 勝出；`availableModels: []` 視同未設＋警告（OQ-2）；`modelOverrides` 不存在於本 codebase，「M 為映射前邏輯模型名」天然成立。
- **FR-175-07（enforce）**：Default 解析結果不在清單且非空 → 改解析為清單順序首個未被 deny 的條目（OQ-6，不查 endpoint）；無可用條目 → 啟動失敗（exit ≠ 0），錯誤訊息含清單與被 deny 者、不含憑證。`enforce=false` → 維持原解析。改道時 `load_with_report` 推一條 notice（含 from／to）至 `warning_lines()`（AC-175-07）。
- **FR-175-08**：(a) 啟動路徑（`--model`、`model.name`、Default 被 deny）：stderr＋`exit(1)`；(b) `/model X`：拒絕切換、stderr 說明、維持現值。
- **FR-175-09**：`/model`（無參數）過濾清單；全被過濾時顯示「No models available: every endpoint model is excluded by the configured model policy (availableModels/deniedModels).」而非空清單。
- **FR-175-10**：`filter_fallback_chain(chain, &policy) -> (Vec<String>, usize)` 已實作為獨立可測函式（`model_policy.rs`），使用同一套 `is_allowed`（含 deny）。**未接線**：本分支尚無 SA-174 的 chain 解析路徑，不能呼叫。**整合狀態：獨立過濾函式待接線**——SA-174 合入後，由其 chain 解析處呼叫；`removed > 0` 時發一條警告（單行、stderr、走 `warning_lines()`）；回傳空 vec 時呼叫端應視同鏈未設。FR-175-10 承接 FR-174-13（SA-174）；交叉驗收 FR-174-13 ↔ FR-175-10，由 platform 批次執行。
- **FR-175-11**：subagent 模型參數（`AgentTool` 的 `model` 引數）於 `validate_args` 過政策閘；違規 → 拒絕 spawn、錯誤訊息含允許清單；主 session 不受影響。**skill 無模型參數**（`oh-my-moda-skills` 無 `model` 落點，已 grep 確認），無可掛載位置；advisor 無對應實作。註：`AgentTool` 原 `new()` 保留供既有測試使用（未注入 settings 時僅保留既有列舉校驗）；正式組裝路徑（`Agent::new`）一律注入 settings。
- **FR-175-12**：全部於 `load_with_report`／`merge_and_validate` 計算一次並快取於 `Settings.model_policy`；無熱更新；子行程由同一路徑載入 → 相同清單；判定純函式（NFR-175-04）。
- **FR-175-13**：所有新增警告均為單行、無機密、無 ANSI，經 `warnings` → `warning_lines()`／`warning_lines_once()` 輸出至 stderr；`--output-format json` 的 stdout 未新增任何輸出。
- **FR-175-14**：未設任何鍵時 `model_policy` 為預設（無 deny、無清單、`enforce=false`、match=prefix）→ `is_allowed` 恆真、`resolve_default` 恆 `Unchanged`、`startup_model_error()` 恆 `None`、`/model` 過濾不減少列表；`--model x` 行為與現行一致。
- **FR-175-15**：四鍵型別錯誤各自視同未設＋一條警告；`serde_json::from_value`＋`map_err`，無 panic 路徑；不觸碰權限 fail-closed 語意。
- **OQ-1（層序）**：`deniedModels`／`availableModelsMatch` 僅 managed；file 層出現→忽略＋警告。`enforceAvailableModels`：managed 存在（含無效值）→ managed 勝出、file 忽略＋警告；否則讀 file；型別錯誤→`false`＋警告。`availableModels`：managed 存在→managed 勝出、file 忽略＋警告；`availableModelsMatch` 非 `prefix`／`exact` → `prefix`＋警告（含原值）。
- **OQ-2**：`availableModels: []` → 視同未設＋一條警告。
- **OQ-3**：家族別名三態比對（字面／`resolve_model_alias` 後／`claude-<family>-` 前綴）兩種模式皆適用。
- **OQ-4**：exact 模式 dated 例外已採用（見下「已知偏差」1）。
- **OQ-5**：fail-closed（啟動失敗／拒絕切換），未採「警告後放行」。
- **OQ-6**：首個可用＝清單順序首個未被 deny 的條目；不查 endpoint。
- **OQ-7**：FR-175-10 與 FR-174-13 同批；本單僅交付獨立過濾函式＋單測（`req175_fallback_chain_filtering`），整合由 platform 批次驗收。

## 已知偏差與裁決（供 Lead／platform 複核）

1. **FR-175-04 vs AC-175-05 牴觸**：FR-175-04 寫 `E` 須為 `<name>-<major>-<minor>` 才適用日期例外；AC-175-05 要求 `claude-opus-5`（單一數字段）＋`claude-opus-5-20250901` 被允許。**裁決：dated 例外條件採「`E` 末段為純 ASCII 數字」**（`has_trailing_numeric_segment`），同時涵蓋 `claude-opus-4-5` 與 `claude-opus-5`，符合 AC-175-05（可測試驗收條件優先）。
2. **FR-175-05(d) 解讀**：deny 命中的 Default 一律視為 `Blocked`（→ 啟動失敗），不論 `enforceAvailableModels` 為何值。理由：deny 優先於一切，且 OQ-5 已裁決 fail-closed；否則 `--model`／`model.name` 被擋但 Default 放行會形成雙軌。
3. **deny 的比對模式**：採與 allow 相同 `match_mode`（FR-175-05 字面：「比對規則同 FR-175-03/04」）。exact 模式下 deny `claude-opus-5` 不會封鎖 `claude-opus-5-5`——若 PM 欲在 exact 下也封鎖次版本，需另立裁決。
4. **exact 模式＋家族別名**：仍放行整個家族（FR-175-04 後半）。
5. **保留字（best／opusplan／default）**：`deniedModels` 中剔除＋逐條警告；`availableModels` 中剔除＋警告（過濾後為空→視同未設＋警告）；`available_entries()` 內另有 backstop 過濾。
6. **`availableModelsMatch` 型別錯誤**（非字串）→ 視同 `"prefix"`＋警告（FR-175-15）。
7. **GC 路徑**：`/model` 全被過濾時訊息為「No models available: every endpoint model is excluded by the configured model policy (availableModels/deniedModels).」；`--output-format json` 之 stdout 不含此訊息（走 stdout 的僅 `/model` 互動輸出，非 JSON 模式）。
8. **未動項**：REQ-174 檔案、REQ 文件、backlog、`decide()` 權限語意、`resolve_model_alias` 行為。未合併、未 push、未刪 worktree/branch。

## 驗收條件（REQ-175 AC 原文）

- AC-175-01：`availableModels: ["sonnet"]`，`--model opus` → 退出非 0；stderr 列出允許清單 `sonnet`。
- AC-175-02：`availableModels: ["sonnet"]`，settings `model.name="sonnet"` → 正常啟動；`/model` 僅列出清單內模型。
- AC-175-03：managed 設 `deniedModels: ["claude-opus-5-5"]`、file 設 `availableModels: ["opus"]` → `claude-opus-5-5` 不可選（deny 勝出）；`/model` 過濾之。
- AC-175-04：`deniedModels` 出現在 file 層（非 managed）→ 該鍵被忽略＋恰一條警告。
- AC-175-05：`availableModelsMatch: "exact"`、`availableModels: ["claude-opus-5"]` → `--model claude-opus-5-5` 被拒；`--model claude-opus-5-20250901` 被允許（dated 例外，OQ-4）。
- AC-175-06：預設 prefix：`availableModels: ["claude-opus-5"]` → `claude-opus-5-5` 允許。
- AC-175-07：`enforceAvailableModels: true`、`availableModels: ["haiku"]`、無 `--model`、settings 無 model → 啟動使用 `haiku`（清單第一個）；stderr 一行 notice（Default 已被改道，含原解析值與新值）。
- AC-175-08：`enforceAvailableModels` 於 managed 設 `true`、file 設 `false` → 以 managed 為準（file 值忽略＋警告）。
- AC-175-09：`availableModels: []` → 視同未設＋一條警告；行為同未設。
- AC-175-10：`fallbackModel: ["a","b"]`＋`availableModels: ["a"]` → chain 僅 `["a"]`，警告一條。
- AC-175-11：subagent 指定 `model: opus` 且清單為 `["sonnet"]` → spawn 被拒、錯誤訊息含允許清單；主 session 不受影響。
- AC-175-12：未設任何鍵 → `cargo test --workspace` 全過；`--model x` 行為同現行。
- AC-175-13：`availableModels: "sonnet"`（型別錯誤）→ 視同未設＋警告；不 panic。
- AC-175-14：`availableModelsMatch: "bogus"` → 視為 `"prefix"`＋警告。
- AC-175-15：deny 全部命中後 Default 無可用模型 → 啟動失敗、明確錯誤（含清單與被拒者）、exit ≠ 0。

## 測試狀態

- `cargo check --workspace`／`--tests`：通過（僅既有 warning）。**未執行 `cargo test`**（handoff 規定由 platform 批次執行）。
- 新增單元測試（`oh-my-moda-config/src/settings.rs`，共 29 個 `req175_*`）：prefix/exact 比對、dated 例外、家族別名兩模式、deny 優先、deny 無視 allow、enforce 改道/無可用→Blocked、enforce=false 維持、deny-Default 無 enforce 亦 Blocked、fallback chain 過濾、file/managed 層序（deniedModels、availableModelsMatch、enforce、availableModels）、空陣列、型別錯誤、保留字過濾、無鍵時零行為變更、錯誤訊息含清單。
- `oh-my-moda-agent/tests/tool/agent_validation_test.rs`：新增 `test_validate_args_subagent_model_rejected_by_policy`（AC-175-11）。

## 請 platform 批次執行時注意

1. `cargo test --workspace` 全量；重點關注 AC-175-01～15（尤其 AC-175-07 的 stderr 一行 notice、AC-175-10 需 SA-174 合入後才可端到端驗）。
2. FR-175-10／FR-174-13 交叉驗收：chain 解析處接 `filter_fallback_chain`，removed>0 時發一條警告；空 chain 視同未設。
3. 部署後以 `deploy-ommd.sh` 的 smoke test 驗證未設任何鍵時行為與前版一致（FR-175-14）。

## 後續

- 不 merge、不 push、不刪 worktree／分支；交由 Lead／platform 批次整合。
- 回報 Lead（wD:pT）已完成。
