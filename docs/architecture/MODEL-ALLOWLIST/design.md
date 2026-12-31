# 允許清單的單一判斷

architect，2027-01-01。程式對照 main `7d69002d1`，實測為部署版 `b696c428b`。路徑省略 `oh-my-moda/crates/oh-my-moda-` 與 `src/`。

## 1. 結論

**用一個函式把「名稱＋來源」換成 `ApprovedModel`，建立模型用戶端只接受這個型別。** 忘記檢查的入口無法編譯。

- 修掉盤點的 A3、B1、B2、B3，以及 B4、B5 在允許清單這一側的問題。
- D-411 的封鎖把關保留，作為送出前的第二道。
- 分五批，第 2 批就修完已知缺口；其餘是型別遷移。

**設計時另外發現兩個缺口，都已重現**（`POLICY-ENTRY-AUDIT/model/out-env-alias.txt`），需要 pm 裁決：

| # | 缺口 | Claude Code |
|---|---|---|
| V1 | 只允許 `stub` 時，使用者設 `OMMD_MODEL=m1`（環境變數或自己的設定檔 `env`），`m1` 照樣送出 | `ANTHROPIC_MODEL` 受清單限制，改用預設模型並警告 |
| V2 | 只允許 `opus` 時，使用者設 `OMMD_DEFAULT_OPUS_MODEL=m1`，`--model opus` 與 `--model m1` 都送出 `m1` | 別名變數不能把允許的別名導向清單外的模型 |

V1、V2 讓任何使用者都能繞過 managed 的 `availableModels`。V1 可由管理者開 `enforceAvailableModels` 擋住；V2 沒有對應的設定，管理者只能不寫家族名稱。

Claude Code 的規則取自官方文件 `model-config` 的「Restrict model selection」，沒有實測。

## 2. 型別

新檔 `config/model_choice.rs`：

```rust
/// 已通過模型政策、可以送出的模型。欄位私有，只有本模組能建立。
#[derive(Clone, Debug)]
pub struct ApprovedModel { name: String, target: ProviderRef }

pub enum ModelSource { Explicit, Environment, Agent, Restored, Subagent, Fallback, Helper, ServerSwitch }

pub enum Refusal { Denied { name: String }, NotListed { name: String }, Invalid(String) }

impl Settings {
    pub fn approve(&self, name: &str, source: ModelSource) -> Result<ApprovedModel, Refusal>;
    /// 會話的預設模型；套用 enforce 改道。未設定模型時為 `Ok(None)`。
    pub fn approve_default(&self) -> Result<Option<ApprovedModel>, Refusal>;
}
```

- **不實作 `Deserialize`、`From<String>`、`Default`。** 從會話紀錄讀回的是字串，必須重新核准。
- 沒有「略過檢查」的建構函式。測試用允許所有模型的 `Settings` 取得。
- `approve` 只回報結果，不印訊息、不結束行程；被拒後怎麼做由呼叫端決定（第 3 節）。
- 沿用會話模型時傳遞同一個 `ApprovedModel`，不重新核准。否則未開 `enforceAvailableModels` 時，清單外的預設模型會在子代理被誤擋。

### 名稱比對

只有這裡做正規化：

1. 展開別名。
2. `resolve_provider` 決定供應商；屬於 moda 時去掉 `moda/`。沒有自訂供應商時不切開（NFR-323-03）。
3. **封鎖**：原名稱、展開後、去前綴後、`modelOverrides` 改寫後，任一符合就拒絕。與 D-411 共用同一個函式。
4. **允許**：只看去前綴後的邏輯名稱，不看 `modelOverrides` 改寫後的名稱（FR-175-06）。自訂供應商照 `is_allowed_custom`。

與現況的差別：允許 `m1` 時，`moda/m1` 由誤擋改為允許；Agent 工具給 `opus` 而別名展開為 `m1` 時也一樣。

## 3. 來源與被拒後的行為

| 來源 | 入口 | 查允許清單 | 不在清單時 | 現況 |
|---|---|---|---|---|
| `Explicit` | `--model`、設定 `model.name`、`critique --model` | 是 | 結束碼 1（FR-175-08） | critique 不查（B2） |
| `Explicit` | `/model` | 是 | 拒絕，維持原模型 | 正確 |
| `Environment` | `OMMD_MODEL` 與設定檔 `env` | **pm 裁決（V1）** | 建議：改用清單第一個可用的模型並警告 | 只在 enforce 時查 |
| `Agent` | `--agent`、設定 `agent` 的模型 | 是 | 結束碼 1 | 取不到模型清單時不查（A3） |
| `Restored` | `--continue`、`--resume` 還原的模型 | 是 | 改用會話預設模型並警告 | 不查（B1） |
| `Subagent` | Agent 工具參數、代理定義 | 是 | 改用上層模型並警告（FR-175-11） | 比對未展開的別名（B4） |
| `Fallback` | `fallbackModel`、`--fallback-model` | 是 | 移除該項並警告（FR-175-10） | `moda/` 前綴（B5） |
| `Helper` | 分類器變數、`/goal` 評估模型 | **建議是** | 改用會話模型，寫入 debug log | 不查（C1） |
| `ServerSwitch` | 安全機制的替代模型 | **建議是** | 視為沒有替代模型，回報原錯誤 | 不查（C1） |

**封鎖不分來源，一律判斷。** 分類器被封鎖時照 D-411：視為無法判定，不放行工具。

- `Restored`：Claude Code 對清單外的還原模型改走一般優先順序。還原的名稱若等於目前的預設模型，直接用預設模型，不套清單。
- `Helper`：Claude Code 對 `CLAUDE_CODE_AUTO_MODE_MODEL` 的規則相同，被擋時當作沒設。`/goal` 沒有找到對應條文，依同一原則處理。
- `ServerSwitch`：Claude Code 的自動切換只換到允許的模型或預設模型。

### 需要 pm 裁決

1. **V1**：建議照 Claude Code。環境變數視為明確指定；ommd 沒有內建預設模型，所以改用 `first_available`，沒有可用模型時結束碼 1。**相容性：**管理者設了清單而沒開 enforce、使用者又用清單外的 `OMMD_MODEL` 時，模型會改變，需寫入 changelog。由 managed 的 `env` 提供 `OMMD_MODEL` 時仍算預設模型，不套清單。
2. **V2**：建議家族條目只比對 `claude-<家族>-…`，以及 **managed 的 `env` 所設**的別名變數。使用者自己設的別名變數仍可使用，但展開後的名稱要另外在清單內。
3. `Helper`、`ServerSwitch` 套用允許清單，並補進 FR-175-11。

裁決前，`Environment` 維持現行行為；改變時只動 `approve` 的一個分支。

## 4. 建立用戶端

`agent/model_access.rs` 與 `route.rs` 改收 `&ApprovedModel`：

| 函式 | 改動 |
|---|---|
| `model_for`、`switch` | 參數由 `&str` 改為 `&ApprovedModel`；`with_model` 只在 `switch` 內呼叫 |
| `anthropic`、`anthropic_or_setup_token`、`moda_with_model` | 改為模組內部使用，只由 `model_for` 的建立方式選用 |
| `moda_session`、`cli/setup.rs` `build_model`、`agent/tool/agent.rs` `default_model` | 改收 `&ApprovedModel`；不再自己讀 `settings.model_name()` |
| **新增** `endpoint_models(settings)` | 只能列出模型，不能送訊息 |

`endpoint_models` 取代目前為了 `list_models()` 而建立完整用戶端的 8 處：`setup.rs`、`setup/model_unset.rs`、`session_agent.rs`、`interactive/model_command.rs`（2 處）、`interactive/status_view.rs`、`commands/list_models.rs`（2 處）。這些地方沒有要送出的模型，不應要求核准。

`setup-token` 驗證自己帶入新憑證，保留直接建立，列入機械檢查的清單。

沒有設定模型時，`Agent::new` 需要一個不會送出的用戶端：沿用 `UnsupportedModel`，錯誤文字與現在相同。實作時以既有測試確認 `subagent`、`session`、`plugin` 子命令不受影響。

## 5. 分批

在 D-409、D-411 合入後開始，兩者改同一批檔案。

| 批 | 內容 | 行為改變 |
|---|---|---|
| 1 | `model_choice.rs` 與單元測試；`model_allowed`、`model_reject_message`、`filter_fallbacks` 改由它計算 | 第 2 節「與現況的差別」 |
| 2 | 修 A3、B1、B2、B3：四個入口改呼叫 `approve`、`approve_default` | 缺口關閉 |
| 3 | `endpoint_models`，遷移 8 處 | 無 |
| 4 | `model_access` 改收 `&ApprovedModel`，遷移其餘呼叫端 | 無 |
| 5 | V1、V2、`Helper`、`ServerSwitch`，依 pm 裁決 | 依裁決 |

第 2 批各入口：

- **A3** `session_agent.rs` `exit_if_unavailable`：先核准，再查端點清單。查詢失敗只略過「是否存在」的檢查。
- **B1** `session_agent.rs`：`stored_agent_model` 以 `Restored` 核准。
- **B2** `critique.rs`：改用 `load_cli_settings`，`--model` 以 `Explicit` 核准。
- **B3** `remote_control/session.rs`：每條連線載入設定後呼叫 `approve_default`；被拒時回覆錯誤並關閉該連線，伺服器不結束。

第 4 批之後，把 `model_allowed`、`is_allowed`、`is_denied` 縮為 `pub(crate)`；CLI 列表過濾改用 `settings.selectable(name) -> bool`，它不能換到 `ApprovedModel`。

## 6. 測試

- **單元**：來源 × {在清單、不在清單、被封鎖、同時在兩份清單} 的表格測試；名稱用裸名、`moda/`、別名、自訂供應商、`modelOverrides`。
- **整合**：沿用 D-411 的 `World`、`check`，每個入口跑兩次，只差 `availableModels` 是 `["ok"]` 或 `["ok", "m1"]`，斷言 stub 有沒有收到 `m1`，並斷言被拒後的行為（結束碼、改用的模型、警告）。
- **必備對照**：
  - 未開 enforce、managed 提供清單外的預設模型：主對話與子代理都照常送出。
  - 只設 `deniedModels`、完全沒設政策：結果與現在相同（FR-175-14）。
- **編譯期**：`ApprovedModel` 加一個 `compile_fail` 文件測試，確認外部不能直接建立。

## 7. 風險與未驗證

- 第 4 批簽名改動面廣，與同時改 `model_access` 的任務會衝突，建議單獨排程。
- `ApprovedModel` 對應核准當時的設定。遠端控制每條連線重新載入，不可跨連線保存。
- 設計沒有編譯或做原型。
- V1、V2 要能分辨變數來自 managed 的 `env` 還是使用者。目前的程式是否保留這項來源沒有查，實作第 5 批前先確認。
- 背景會話 `attach` 後的模型沒有查；會話紀錄還原模型的其他路徑，實作 B1 時要以 `rg` 再確認一次。
