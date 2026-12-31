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

# 第 2 批開工前實測（CC 2.1.358，2026-12-31）

探針 `probe2.py`、`server2.py`、`run2.py`（同在 `sa-tmp/sa-412/`），輸出在 `out/`。網址處理程式以假的 `BROWSER`／`xdg-open` 記錄參數。

| 項目 | CC 實測 | 輸出 | 與 PM 裁決 |
|---|---|---|---|
| 非 http(s) 網址（`file:`、`myapp:`、`javascript:`、`mailto:`） | 對話框多一行 `This isn’t a valid http or https link, so it won’t open from here.`；仍有 `Accept`、`Decline`。按 `Accept` 回 `accept`、進等待畫面，網址處理程式沒有被呼叫。對照 `http:`：呼叫一次 | `u2-{file,custom,js,mailto,http}.txt` | **與裁決（OQ-2「其他只能 `Decline`」）不同，待 PM 重裁**。「不開啟」一致 |
| 子代理，`-p` | 回 `cancel` | `sub-p.txt` | 一致（OQ-3） |
| 子代理，互動（此版本一律轉背景，`run_in_background` 真假皆同） | 主畫面顯示一般表單對話框（不標子代理名稱），`Accept` 的值送達 | `sub-fg.txt`、`sub-bg.txt` | 一致（有可回答的畫面） |
| 閒置（沒有進行中的工具呼叫），互動 | 顯示對話框，可回 `accept` | `idle-tui.txt` | **與裁決（閒置回 `cancel`）不同，待 PM 重裁** |
| 沒有進行中的工具呼叫，`-p`（模型請求期間） | 立即回 `cancel` | `idle-p.txt` | 一致 |
| 對話框等待與 `MCP_TOOL_TIMEOUT=5000` | **計入**。5 秒時工具呼叫失敗（`timed out after 5s`、`notifications/cancelled`）；對話框留在畫面，之後回答仍送給伺服器。表單與 URL 相同 | `to-wait-tui.txt`、`to-wait-url.txt` | **與裁決（對話框期間暫停工具逾時）不同，待 PM 重裁** |
| `Elicitation` hook 執行時間，`-p` | 計入：hook 睡 12 秒，5 秒時逾時並回 `cancel` | `to-hook-p.txt` | 同上，待 PM 重裁 |
| 對照：沒有 elicitation，工具慢 12 秒 | 同樣 5 秒逾時 | `to-slow-p.txt`、`to-slow-tui.txt` | — |
| 對照：`-p` 立即回 `cancel` | 不逾時 | `to-fast-p.txt` | — |

驗收（第 2 批；標「依現行裁決」者在 PM 重裁後可能改）：

- AC-400-10（OQ-2）：URL 模式送 `file:///etc/passwd` → 畫面指出不是 http/https、網址處理程式沒有被呼叫；`Accept`、`Decline` 都可選，`Accept` 回 `accept`。對照：`http:` 按 `Accept` → 呼叫一次。
- AC-400-11（OQ-3）：`-p` 子代理的工具呼叫收到請求 → 伺服器收到 `cancel`。互動中背景子代理 → 出現對話框，填的值送達。
- AC-400-12（閒置）：互動閒置時伺服器送請求 → 出現對話框，回答送達。對照：`-p` → `cancel`。
- AC-400-13（逾時）：`MCP_TOOL_TIMEOUT=5000`，對話框停 12 秒 → 工具呼叫 5 秒逾時失敗。對照：`MCP_TOOL_TIMEOUT` 與伺服器 `timeout` 都未設定時，對話框停超過 600 秒後回答 → 仍取得結果（以可縮短預設值的測試驗證）。

**PM 重裁（2026-12-31，取代閒置與逾時的前次裁決及 OQ-2 的「只能 `Decline`」）：**
1. 非 http(s) 網址照 CC：顯示不會開啟的說明，`Accept`、`Decline` 都可選，永不開啟。
2. 互動閒置時照 CC 顯示對話框。
3. 逾時：使用者有設定 `MCP_TOOL_TIMEOUT` 或伺服器 `timeout` 時照 CC，等待時間與 hook 時間計入。兩者都沒設定時，對話框等待不計入 ommd 的 600 秒預設（預設值小，計入會中斷正在填表的使用者）。CC 的預設值由 sa 查證；若 CC 預設也短於 1 小時，回報重裁。
   - 2026-12-31 查證（sa，官方文件 env-vars、mcp 頁）：CC 預設 100000000 ms（約 28 小時），不需重裁。另有閒置逾時 `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`（stdio 30 分、HTTP／SSE／WS 5 分）與 HTTP／SSE 單一請求 60 秒；是否在等待對話框期間計時，文件查得、未實測。第 2 批開工前由 sa 實測，ommd 照 CC。

**閒置逾時與單一請求時限實測（CC 2.1.358，2026-12-31，sa；互動模式、表單、loopback 假 server，HTTP 為 streamable HTTP；`sa-tmp/sa-412/probe3.py`、`run3.py`）**：三項在對話框等待期間都不觸發逾時，與「ommd 照 CC」一致，無需重裁。

| 項目 | 有 elicitation | 對照（沒有 elicitation） | 輸出（`out/`） |
|---|---|---|---|
| stdio 閒置逾時（`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT=5000`） | 對話框停 53 秒後 `Accept`，取得結果 | 工具靜默 45 秒 → 約 30 秒失敗（`sent no response or progress for 30s; aborting`） | `idle-stdio-{wait,ctrl}.txt` |
| HTTP 閒置逾時（同上） | 同上，停 53 秒，取得結果 | 同上，約 30 秒失敗 | `idle-http-{wait,ctrl}.txt` |
| HTTP 單一請求 60 秒：請求經 GET 串流送出，`tools/call` 的 POST 尚無回應標頭 | 停 88 秒後 `Accept`，取得結果 | 80 秒才送回應標頭 → 60 秒失敗（`The operation timed out.`） | `req-http-viaget.txt`、`req-http-ctrl-noheader.txt` |
| 同上：請求經該 POST 的 SSE 回應送出（標頭已送） | 停 88 秒，取得結果 | 標頭立即送、80 秒才送結果 → 成功（60 秒只管回應開始前） | `req-http-inline.txt`、`req-http-ctrl-silent.txt` |

- 閒置值設 5000，實際約 30 秒才中止；30 秒以下的行為不可依此推定。
- AC-400-14（閒置與單一請求時限）：閒置逾時縮短後，對話框停超過該值再回答 → 取得結果；HTTP 的 `tools/call` 尚無回應標頭時，對話框停超過 60 秒再回答 → 取得結果。對照：沒有 elicitation 的同樣靜默 → 失敗。

# 開放問題
| 編號 | 問題 | 建議 |
|---|---|---|
| OQ-1 | 分批期間互動模式是否宣告能力 | 不宣告：沒有對話框時宣告，伺服器會拿到無人回答的請求。第 2 批完成後依 FR-400-01 |
| OQ-2 | URL 模式是否限制 scheme | 只開 `http`、`https`，其他只能 `Decline`（ommd 自訂的安全限制）。CC 的行為未查 |
| OQ-3 | 子代理、背景會話收到請求時怎麼辦 | 沒有可回答的畫面時回 `cancel`。CC 的行為未實測 |

**PM 裁決（2026-12-31）：** OQ-1～3 全部照建議。OQ-2、OQ-3 的 CC 行為未查：第 2 批開工前由 sa 實測，CC 不同時回報 PM 重裁。

# 未實測
伺服器送完成通知後等待畫面如何關閉、`Skip confirmation`、`Reopen URL`；`multiSelect` 型 enum、`format`（email、date）與字串長度限制的提示；同時多個請求的排隊；舊式 SSE、WebSocket 傳輸與協定 2026-07-28 的閒置與逾時行為；對話框關閉後閒置與單一請求計時是重新起算或扣除已用時間；`-p` 與 hook 執行期間的閒置逾時；外掛伺服器的 matcher 名稱形式。

# 變更紀錄
- 2026-12-31：初版（SA-412，REQ-399 OQ-1）。
- 2026-12-31：第 2 批開工前實測（非 http 網址、子代理、閒置、逾時），新增 AC-400-10～13；三處與裁決不同，待 PM 重裁（sa，CC 2.1.358）。
- 2026-12-31：實測閒置逾時（stdio、HTTP）與 HTTP 單一請求 60 秒，對話框等待期間皆不觸發；新增 AC-400-14（sa，CC 2.1.358）。
