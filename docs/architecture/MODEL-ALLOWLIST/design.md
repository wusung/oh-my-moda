# 允許清單的單一判斷

architect，2027-01-01，依 pm 對 D-415 與 D-414 的裁決更新。程式對照 D-409（`eb91a319b`）與 D-411（`12c959a38`）；實測為部署版 `b696c428b`。路徑省略 `oh-my-moda/crates/oh-my-moda-` 與 `src/`。第 1、2 批的派工規格在 `batches.md`。

## 1. 結論

**用一個函式把名稱換成 `ApprovedModel`，建立模型用戶端最後只接受這個型別。** 忘記檢查的入口無法編譯。

裁決後規則變得更簡單：**除了管理者指定的預設模型，所有名稱都要在清單內。** 原設計的「來源」參數因此刪除。

| 已納入的裁決 | 出處 |
|---|---|
| `OMMD_MODEL` 與別名環境變數指向的模型受 `availableModels` 限制，照所在路徑的既有規則處理 | REQ-175 FR-175-08 |
| `availableModels` 型別錯誤、`null`、`[]` 都只剩預設模型 | REQ-175 末節，D-414 |

## 2. 「預設模型」的定義（pm 已裁決，REQ-175）

**兩項裁決合起來，必須說清楚誰能指定預設模型。** ommd 沒有內建預設，沒有寫 `model.name` 時就用 `OMMD_MODEL`。若使用者設的 `OMMD_MODEL` 仍算預設，清單寫成 `[]` 時，任何人都能用它指定任何模型。

定義：

> 預設模型＝managed 設定的 `model.name`，或 managed 的 `env` 提供的 `OMMD_MODEL`（含舊名 `ANTHROPIC_MODEL`）。兩者都有時採用 `model.name`。值是別名時，別名變數也必須由 managed 提供，或沒有設定。

| 情形（未開 enforce） | 結果 |
|---|---|
| managed 提供 `OMMD_MODEL=m1`，`m1` 不在清單 | 可用（FR-175-07） |
| managed 設 `model.name=m1`，`m1` 不在清單 | 可用；現行為結束碼 1 |
| 使用者提供 `OMMD_MODEL=m1`，`m1` 不在清單 | 結束碼 1 |
| managed 提供 `OMMD_MODEL=opus`，使用者設 `OMMD_DEFAULT_OPUS_MODEL=m1` | `m1` 不在清單就結束碼 1 |
| 清單只剩預設，managed 沒有提供預設 | 沒有模型可用，結束碼 1，說明原因 |

- 使用者無法蓋掉 managed 的同名變數，因為 `settings_env` 以 managed 為先。使用者可以改設優先的新名 `OMMD_MODEL`，蓋過 managed 的 `ANTHROPIC_MODEL`；這時算使用者指定，要查清單。
- **開 `enforceAvailableModels` 時不變**：清單外的 `OMMD_MODEL` 改用清單第一個可用的模型（FR-175-07）。結果一定在清單內，不必改成結束。
- 最後一列的影響：managed 檔把 `availableModels` 寫錯型別時，沒有同時指定預設模型的機器都不能送出請求。這是裁決的直接結果，使用說明要建議兩者一起設。

管理者有預設、使用者又自己指定清單外的模型時，結果見 `batches.md` 第 1.1 節。

**條文：** AC-175-09 與預設模型的定義已修訂。AC-175-16 的「Default 為 moda」還要註明由 managed 提供；FR-175-06 內文的「空陣列＝未設」已被末節裁決取代，但文字還在。

## 3. 型別

新檔 `config/model_choice.rs`：

```rust
/// 已通過模型政策、可以送出的模型。欄位私有，只有本模組能建立。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovedModel { name: String }          // name()：別名已展開的名稱

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal { Denied(String), NotListed(String), Invalid(String), NoDefault }

impl Settings {
    /// 使用者、代理檔、會話紀錄等指定的名稱。
    pub fn approve(&self, name: &str) -> Result<ApprovedModel, Refusal>;
    /// 沒有另外指定時使用的模型。沒有設定時為 `Ok(None)`。
    pub fn approve_default(&self) -> Result<Option<ApprovedModel>, Refusal>;
    pub fn refusal_message(&self, refusal: &Refusal) -> String;
}
```

- 不實作 `Deserialize`、`From<String>`、`Default`。從會話紀錄讀回的是字串，必須重新核准。
- `approve` 不印訊息、不結束行程；被拒後怎麼做由呼叫端決定。
- 沿用會話模型時傳遞同一個 `ApprovedModel`，不重新核准，否則管理者指定的清單外預設會在子代理被誤擋。

### 名稱比對

1. 展開別名，再以 `resolve_provider` 決定供應商。
2. **封鎖**：原名稱、展開後、去除 `moda/` 後、`modelOverrides` 改寫後，任一符合就拒絕。
3. **允許**：只看展開後的邏輯名稱，不看 `modelOverrides` 改寫後的名稱（FR-175-06）。有自訂供應商時，`m1` 與 `moda/m1` 視為同一個模型。
4. **家族條目**（`opus` 等）允許：`claude-<家族>-…`、別名本身，以及 **managed 提供的**別名變數所指的模型。使用者提供的別名變數不再擴大清單。

封鎖端維持原本較寬的比對，使用者的別名變數不能縮小封鎖範圍。

D-411 的 `ModelGate` 在 `model` crate，保留作為送出前的第二道。兩邊各自展開名稱，以同一組案例的單元測試確認一致。

## 4. 各入口被拒後的行為

| 入口 | 不在清單時 | 現況 |
|---|---|---|
| `--model`、使用者的 `model.name` | 結束碼 1 | 正確 |
| `/model` | 拒絕，維持原模型 | 正確 |
| `OMMD_MODEL`（使用者提供） | 結束碼 1 | 不查（V1） |
| `--agent`、設定 `agent` 的模型 | 結束碼 1 | 取不到端點清單時不查（A3） |
| `--continue`、`--resume` 還原的模型 | 改用預設模型並警告；預設也不合規則結束碼 1 | 不查（B1） |
| `auto-mode critique` | 結束碼 1 | 不查（B2） |
| `--remote-control` | 回覆錯誤並關閉該連線，伺服器繼續 | 不查（B3） |
| `agent-prompt`、`forward-subagent`、`ultrareview` 的預設模型 | 結束碼 1 | 不查（V1） |
| Agent 工具參數、代理定義 | 改用上層模型並警告（FR-175-11） | 使用者的別名變數可繞過（V2） |
| `fallbackModel`、`--fallback-model` | 移除該項並警告（FR-175-10） | 誤擋清單中有 `m1` 時的 `moda/m1` |
| `/goal` 評估（讀 `OMMD_DEFAULT_HAIKU_MODEL`） | 改用會話模型，寫入 debug log | 不查（C1、V2） |

**只在模型確定要使用時才檢查 `OMMD_MODEL`，不放進啟動守門。** 否則使用者的 shell 留有清單外的 `OMMD_MODEL` 時，連 `--model <清單內的模型>` 都會被拒。

### 尚未裁決

`CLAUDE_CODE_AUTO_MODE_MODEL` 與安全機制的替代模型不屬於別名變數，裁決沒有涵蓋，第 1、2 批不改。Claude Code 文件：前者在清單外時當作沒設；後者只換到允許的模型或預設模型。建議照做，排入第 5 批。

## 5. 建立用戶端（第 3、4 批）

| 函式 | 改動 |
|---|---|
| `model_for`、`switch` | 參數由 `&str` 改為 `&ApprovedModel` |
| `anthropic`、`anthropic_or_setup_token`、`moda_with_model` | 改為模組內部使用 |
| `moda_session`、`build_model`、`agent/tool/agent.rs` `default_model` | 改收 `&ApprovedModel` |
| **新增** `endpoint_models(settings)` | 只能列出模型，不能送訊息；取代目前為列出模型而建立完整用戶端的 8 處 |

`setup-token` 驗證自己帶入新憑證，保留直接建立。沒有設定模型時沿用 `UnsupportedModel`，錯誤文字不變。

## 6. 分批

| 批 | 內容 | 行為改變 |
|---|---|---|
| 1 | 型別、比對、變數來源、預設模型的判斷 | 別名變數（V2）、`moda/` 前綴 |
| 2 | 各入口改呼叫 `approve`、`approve_default` | A3、B1、B2、B3、V1、`/goal` |
| 3 | `endpoint_models`，遷移 8 處 | 無 |
| 4 | `model_access` 改收 `&ApprovedModel`；`is_allowed`、`is_denied` 縮為 `pub(crate)` | 無 |
| 5 | 分類器變數、安全機制的替代模型 | 依裁決 |

第 1、2 批同一個 PR、分兩次審查。只合入第 1 批時，V1 仍未修好。

## 7. 相容性（寫入 changelog）

- managed 的 `model.name` 不在清單時，由結束碼 1 改為可用；開 enforce 時改用清單第一個可用的模型。
- 設了 `availableModels` 而沒開 enforce 時，清單外的 `OMMD_MODEL` 由可用改為結束碼 1。使用者自己的設定檔設了清單也一樣。
- 清單寫 `opus`、別名變數由使用者提供時，要把實際的模型名稱加進清單，或由 managed 的 `env` 提供變數。
- 沒有設定清單時，行為不變（FR-175-14）。

## 8. 未驗證

- 設計沒有編譯或做原型。
- Claude Code 的規則取自官方文件 `model-config`，沒有實測；型別錯誤與 `[]` 是 sa 實測。
- D-414 還沒有 commit；`[]` 的表示方式對照它目前工作目錄的內容，只處理 managed 設定。
