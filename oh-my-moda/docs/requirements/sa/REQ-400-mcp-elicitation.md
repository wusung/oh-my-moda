# REQ-400：MCP elicitation

**狀態：** 已採用（PM 2026-12-31，274c649d9），OQ-1～3 裁決見「開放問題」。**任務：** SA-412。
**來源：** https://code.claude.com/docs/en/mcp 「Respond to MCP elicitation requests」、https://code.claude.com/docs/en/hooks 「Elicitation」「ElicitationResult」（2026-12-31 讀取）。實測：CC 2.1.357，bwrap 斷網、stdio MCP 探針、假金鑰；`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-412/out`（以下只寫檔名）。
**相關：** REQ-319、REQ-399（多回合請求）、REQ-309（hooks）。

# 功能描述
MCP 伺服器在工作中向使用者要資料（`elicitation/create`）。互動模式顯示對話框，使用者填寫、拒絕或取消；`Elicitation`、`ElicitationResult` hook 可代答或改寫。

# 現況（ommd main，只讀程式）
- 不宣告 `elicitation` 能力（stdio `oh-my-moda-mcp/src/era.rs:332`、WebSocket `ws.rs:63`、HTTP `http/era.rs:127`）。
- 伺服器仍送請求時回最小回覆（`reader.rs` 的 `server_request_reply`、`http/response.rs:162`），沒有詢問畫面。
- `Elicitation`、`ElicitationResult` 列在不支援事件（`oh-my-moda-config/src/settings/hook_events.rs:30-31`）。

# 功能需求
- **FR-400-01 能力宣告：** 對使用者設定的 stdio、HTTP、SSE、WebSocket 伺服器宣告 `elicitation: {"form": {}, "url": {}}`，新舊協定版本相同。實測 `p-form.txt`。互動模式的宣告只能在 FR-400-02～06 完成後加上；`-p` 在 FR-400-04～06 完成後即宣告（分批過渡，見 OQ-1）。
- **FR-400-02 表單對話框：** 互動模式顯示伺服器名稱、`message`、各欄位（依 schema 順序，必填加 `*`，有 `description` 顯示在下一行）與 `Accept`、`Decline`。實測 `tui-form-ok-rsilent.txt`。
  - `↑`／`↓` 移動；在欄位上按 `Enter` 移到下一欄。
  - 文字與數字直接輸入；不合 schema 時在該欄下方顯示原因（例：`Must be an integer between 1 and 120`）。
  - boolean 用空白鍵切換，預先帶入 `default`。enum 按 `→` 展開，選定後顯示所選值。`Backspace` 清除。
  - `Accept` → 回 `accept`，`content` 含有值的欄位（含沒有改動的預設值），型別依 schema；沒有值的欄位省略。
  - 必填欄位空白時按 `Accept`：不送出，跳到該欄並顯示 `This field is required`（`tui-form-empty.txt`）。
  - `Decline` → `decline`；`Esc` → `cancel`（`tui-form-decl.txt`、`tui-form-esc.txt`）。
- **FR-400-03 URL 對話框：** 顯示伺服器名稱、`message`、完整網址與 `Accept`、`Decline`。`Accept` → 以系統的網址處理程式開啟並立即回 `accept`，改顯示等待畫面（`Reopen URL`、`Skip confirmation`、`esc to cancel`）。`Esc` → `cancel`。實測 `tui-url.txt`、`tui-url-esc.txt`。網址以命令參數傳入、不經 shell；超過系統上限時只能 `Decline`（官方文件）。
- **FR-400-04 非互動模式：** `-p` 沒有 hook 回答時立即回 `cancel`，不掛起（`p-form.txt`、`p-url.txt`）。協定 2026-07-28 的 `input_required` 中的 `elicitation/create` 適用同一套處理後重送原請求（REQ-399 實測 P5；取代 FR-399-03 對 `elicitation/create` 的「維持現行錯誤」，重送上限不變）。
- **FR-400-05 `Elicitation` hook：** matcher 比對伺服器名稱。輸入含共用欄位、`mcp_server_name`、`message`、`mode`，表單另有 `requested_schema`，URL 另有 `url`、`elicitation_id`。
  - `hookSpecificOutput.action` 為 `accept`（可帶 `content`）、`decline`、`cancel` → 直接回覆，不顯示對話框，URL 不開啟。
  - exit 2 或頂層 `decision: "block"` → `decline`。其他非零結束碼、沒有輸出 → 照常處理（互動顯示對話框，`-p` 回 `cancel`）。
  - 多個 hook 中任一 `decline` 勝過 `accept`、`cancel`（`p-accept-decline.txt`）。
  - `reason`、`systemMessage`、`continue` 不採用（官方文件）。
  - hook 的 `content` 不依 schema 驗證，原樣送出（`p-bad.txt`）。
- **FR-400-06 `ElicitationResult` hook：** 使用者回覆後、以及 `-p` 自動 `cancel` 後觸發；`Elicitation` hook 已回答時不觸發（`p-accept-rmod.txt`）。輸入含 `mcp_server_name`、`mode`、`action`，有值時含 `content`、`elicitation_id`。
  - `hookSpecificOutput.action` 與 `content` 整個取代原回覆，可把 `cancel`、`decline` 改成 `accept`（`p-rmod.txt`、`tui-form-rmod.txt`）。沒有 `action` 時忽略整個物件（官方文件）。
  - exit 2 → `decline`；exit 1、沒有輸出 → 原回覆（`p-rexit2.txt`、`p-rfail.txt`）。
- **FR-400-07 保密（ommd 自訂）：** 使用者輸入的 `content` 不寫 log、不進入送給模型的訊息；伺服器自己放進工具結果的內容不在此限。`message`、欄位名稱與網址顯示前過濾控制字元。

# 驗收條件
每條用本機假 MCP 伺服器記錄收到的回覆。
- AC-400-01：伺服器記錄的 `initialize` 能力含 `elicitation.form` 與 `elicitation.url`。
- AC-400-02：表單填 `bob`、`30`、boolean 切為否、enum 選第一項 → 收到 `accept` 與四個型別正確的值。對照：同一表單按 `Esc` → `cancel`；選 `Decline` → `decline`。
- AC-400-03：必填空白按 `Accept` → 對話框仍在、伺服器沒有收到回覆；填值後再按 → 收到 `accept`。
- AC-400-04：整數欄輸入 `999`（範圍 1～120）→ 顯示範圍訊息。對照：`30` 沒有訊息。
- AC-400-05：URL 模式按 `Accept`（以假的網址處理程式記錄參數）→ 處理程式收到一次完整網址、伺服器收到 `accept`。對照：按 `Esc` → 處理程式沒有被呼叫、收到 `cancel`。
- AC-400-06：`-p` 不設 hook → 收到 `cancel`，行程 30 秒內結束。
- AC-400-07：`-p` 逐一設 `Elicitation` hook：`accept`、`decline`、exit 2、`decision: block`、exit 1 → 收到 `accept`、`decline`、`decline`、`decline`、`cancel`。matcher 改成別的伺服器名稱 → `cancel`。
- AC-400-08：`-p` 設 `ElicitationResult` hook 回 `accept` 與新值 → 收到新值；exit 2 → `decline`；exit 1 → `cancel`。同時有回答的 `Elicitation` hook → `ElicitationResult` 沒有執行紀錄。
- AC-400-09：AC-400-02 完成後，debug log 與 transcript 中的模型請求不含輸入的 `bob`（伺服器的工具結果不回傳輸入值）。

# 範圍與排序
建議分兩批：第 1 批 FR-400-04～06（`-p` 與 hook，不需畫面）；第 2 批 FR-400-02、03。FR-400-01 在第 2 批完成時開啟；第 1 批只在 `-p` 宣告（ommd 自訂的過渡，見 OQ-1）。

# 開放問題
| 編號 | 問題 | 建議 |
|---|---|---|
| OQ-1 | 分批期間互動模式是否宣告能力 | 不宣告：沒有對話框時宣告，伺服器會拿到無人回答的請求。第 2 批完成後依 FR-400-01 |
| OQ-2 | URL 模式是否限制 scheme | 只開 `http`、`https`，其他只能 `Decline`（ommd 自訂的安全限制）。CC 的行為未查 |
| OQ-3 | 子代理、背景會話收到請求時怎麼辦 | 沒有可回答的畫面時回 `cancel`。CC 的行為未實測 |

**PM 裁決（2026-12-31）：** OQ-1～3 全部照建議。OQ-2、OQ-3 的 CC 行為未查：第 2 批開工前由 sa 實測，CC 不同時回報 PM 重裁。

# 未實測
伺服器送完成通知後等待畫面如何關閉、`Skip confirmation`、`Reopen URL`；`multiSelect` 型 enum、`format`（email、date）與字串長度限制的提示；同時多個請求的排隊；等待對話框是否受 `MCP_TOOL_TIMEOUT` 限制；外掛伺服器的 matcher 名稱形式。

# 變更紀錄
- 2026-12-31：初版（SA-412，REQ-399 OQ-1）。
