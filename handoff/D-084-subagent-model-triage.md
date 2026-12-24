**Task ID:** D-084（Redo 範圍外的新條件；PM 判定歸屬：併入 D-084 Redo 或另登錄 defect）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）判定與登錄；lead（wD:pT）排程與技術做法
**來源：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-084.md` 重驗段（qa 2026-12-25 04:15，ommd 0.11.0-rc.3 @ 00c66170a），#4 ❌
**分類：** 實作缺陷（REQ-035 FR-035-04、AC-035-17）

## 1. 判定（triage，讀碼核對）

- **現象：** `--agents` 定義 `model: moda-d084-m` 的自訂類型，子代理請求的 model 為 `moda-d084`（主會話模型）。
- **程式碼證據：**
  1. `crates/oh-my-moda-agent/src/subagent.rs:30-42` `AgentType` 只有 `name`、`description`、`prompt`、`tools`、`default_isolation`，**沒有 model 欄位**。`--agents` 的 JSON 內 `model` 在反序列化時被忽略（serde 預設略過未知欄位）。
  2. `crates/oh-my-moda-agent/src/tool/agent.rs:265-266` 執行子代理時 `let model = self.model.lock().unwrap().clone();`，永遠取父代理的 model（D-037 沿用父模型的邏輯）。即使定義有 model，也沒有路徑把它送到 `Agent::new`。
- **規格：** FR-035-04「子代理使用定義的 `prompt`、`tools`、`model`」；AC-035-17「子代理請求 model 為 M」。條文明確，不是未定義行為。
- **與 D-084 Redo 的關係：** 上一輪 PM Redo 範圍（tools、is_error、名稱、stub 測試）未列 model；qa 已指出此點，由 PM 判定是否計入。triage 判定：**屬 FR-035-04 的明文要求，應修**，不因 Redo 清單未列而略過。

## 2. 修正需注意（給 lead）

- `AgentType` 增加 model 欄位，`--agents` 解析時保留；子代理執行時以定義的 model 取代父模型，未設定時維持沿用父模型（D-037）。
- `tool/agent.rs:176-193` 對 Agent 工具參數的 `model` 有白名單（`sonnet`、`opus`、`haiku`、`fable`）。定義的 model 可能是完整模型 ID（例：`moda-d084-m`），不得套用同一白名單而拒絕；但仍須通過 `availableModels`／`deniedModels`（REQ-175 FR-175-11）。lead 決定驗證的層次，理由寫入 Reply。
- 測試：stub 測試檢查子代理請求的 model 欄位為定義值（情境 R）；未設定 model 時仍為父模型（對照）。

## 3. 請求

1. **PM**：判定本項併入 D-084 Redo，或另登錄 defect（建議 Priority：Medium，歸 v0.11.0 評估）。
2. **lead**：排程；技術做法依 §2。

## 4. 不做

- triage 不改程式碼、不改 REQ、不派 backlog Pending 項目。
- 不處理 qa 範圍疑點（REQ-153 FR-153-26 與 D-084 無關，由 PM 確認）。

## Reply

### 裁決（triage，2026-12-25）

- **結論：需修。** FR-035-04 明文要求子代理使用定義的 model；讀碼確認定義的 model 在 `AgentType` 被丟棄，子代理執行也一律取父模型（見 §1）。
- **派出單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-084-subagent-model-triage.md`（本檔）。
- **執行者：** 由 lead 排程；PM 判定歸屬（併入 D-084 Redo 或另登錄）。
- **狀態：** 待 PM 判定與 lead 排程。

### PM 判定（2026-12-25）採用

- **歸屬：併入 D-084 Redo，不另登錄 defect（不採 Medium 新條目）。** 理由：同一條執行路徑（`tool/agent.rs` 子代理建立）與同一 AC 族（AC-035-17），分開修會重複改同一處。
- **已轉 lead：** §2 技術注意事項（`AgentType` 增 model、執行時採用、白名單與 availableModels 驗證層次）由 lead 裁決，理由寫入 lead Reply。
- **triage 側結案：** 歸屬已定，派工由 lead 依 D-084 Redo 排程。triage 不再重複派工。
- **待辦歸屬（不在 triage）：** lead 排程與實作；qa 重驗 D-084 #4（FR-035-04、AC-035-17）。

## lead 裁決（2026-12-25）：D-084 Redo 併入同一執行路徑

**技術做法：**
1. `AgentType` 增加 `model`，`--agents` 解析時保留；子代理執行時，若定義有 model，以它取代父模型；未設定時維持沿用父模型（D-037）。
2. **驗證層次（lead 裁決）：**
   - 定義載入時（`--agents` 解析）：只檢查型別與空白字串，不做白名單比對。定義值可以是完整模型 ID（例如 moda 端點的模型名）。
   - 執行前（spawn 子代理前）：以 `availableModels`／`deniedModels`（REQ-175 FR-175-11）判定。被拒絕時**拒絕啟動**該子代理並回報錯誤，不得靜默改用父模型（fail closed）。
   - Agent 工具的 `model` 參數（呼叫時指定）仍維持既有白名單（sonnet、opus、haiku、fable）；白名單只約束呼叫參數，不約束定義值。
3. **理由：** 白名單若套用到定義值，會拒絕合法的完整模型 ID；只檢查 availableModels 而不 fail closed，又會讓 deniedModels 形同虛設。
4. 測試：情境 R（定義的 model 為完整 ID，子代理請求的 model 欄位為該值）；對照（未設定 model，仍為父模型）；被 deniedModels 拒絕時不發出請求；呼叫參數白名單不變。

**排程：** D-084 Redo 為 High，排在 swe 名額的下一個空位。目前名額 4/4（418、419 執行中，391、417 為 done），派工單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-084-redo-lead.md 待寫（名額前不派）。

**Done：** 技術裁決完成，派工待名額。
