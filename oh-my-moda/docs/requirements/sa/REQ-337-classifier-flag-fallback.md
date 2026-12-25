# REQ-337：安全分類器標記時的自動模型切換

**狀態：** 已採用（PM 2026-12-25，backlog SA-400，f4ef2de4d）；Blocked，標記格式未實測。**任務：** SA-400。
**相關：** REQ-174（`fallbackModel` 備援鏈，5xx 與過載）、REQ-029（占位，`--fallback-model`）、REQ-086（effort，切換後保留）、REQ-175（模型允許清單）、REQ-177（modelOverrides）、REQ-289（auto 模式）、REQ-003（`/config`）、REQ-323／REQ-326（多供應商，Bedrock／Foundry 的對應設定）。

# 功能描述
模型的安全分類器標記一則請求（常見為網路安全、生物、密碼分析內容）時，CC 可以把同一則請求改在對應類別的備援模型上重跑，會話之後續用該備援模型。使用者可以設定每次都詢問、或停用此行為。

# 歸屬
REQ-174 只處理主模型過載、不可用與 5xx，明文排除「安全分類器標記」。搜尋 REQ 全文沒有任何條文涵蓋此行為，`switchModelsOnFlag` 設定鍵也沒有對應條文。與 REQ-174 不同：觸發來源是模型回傳的拒絕訊號，不是 HTTP 錯誤。

# 實測
〔實〕CC 2.1.358，隔離 HOME，假金鑰，連線至不存在的端點（只測設定載入）。輸出在 `ommd-sandbox/sa-tmp/sa-cl/w/`。
- `switchModelsOnFlag: false`：設定載入，CC 進入 API 呼叫（回 ECONNREFUSED，表示設定通過驗證）。
- `switchModelsOnFlag: "nope"`（型別錯誤）：CC 顯示「These settings did not load, so nothing in them is in effect」，整個 settings 檔不生效，包括 hooks、權限規則與沙箱設定。
- **未實測：** 觸發分類器標記的條件、標記在 API 回應中的格式、切換後的通知文字、`/config` 選單的選項文字。本機 stub 無法產生真實標記，原始回應格式文件也沒有寫明，只能由 CC 讀取的字串推測，因此不得作為實作依據。

〔文〕https://code.claude.com/docs/en/model-config.md「Automatic model fallback」、「Ask before switching」、「Subagents switch or fail without asking」、「Effort level after a fallback」、「Fallback for cryptanalysis flags」（2026-12-25 擷取，`ommd-sandbox/sa-tmp/sa-cl/model-config.md`）。

# 功能需求
- **FR-337-01（觸發）：** 模型回傳分類器標記的拒絕訊號時，依標記類別查表（FR-337-03）決定是否切換。非標記的拒絕（一般拒絕、工具錯誤、5xx）不走本條，依 REQ-174 或原行為。
- **FR-337-02（切換範圍）：** 標記的請求依 FR-337-03 在備援模型上重跑。切換後會話續用備援模型，直到使用者以 `/model` 改回（文件：After a fallback, the session continues on the fallback model）。子代理的切換不改變會話模型（見 FR-337-07）。
- **FR-337-03（備援對照表）：** 依文件表格實作，每個 `主模型 × 類別` 有一個備援或「無備援」。表中沒有的模型，視為「無備援」，請求以拒絕結束。表內容由 PM 核對版本後寫入設定檔，不硬寫在程式（ommd 自訂，理由：模型清單來自 moda 端點，見 AGENTS.md 產品原則）。
- **FR-337-04（無備援）：** 類別沒有備援時不詢問，請求以拒絕結束，訊息照文件（文字由 ommd 自訂）。
- **FR-337-05（`switchModelsOnFlag`）：** settings 鍵，型別布林，值為 `true`（自動切換）、`false`（每次詢問）。缺省為互動詢問、`-p` 拒絕（OQ-1）。型別錯誤時依 REQ-011 的設定驗證規則處理，不得讓整個 settings 檔靜默失效（對照 CC 實測）。
  - 寫在使用者層、`--settings`、managed 層；專案層不得覆寫（OQ-2 裁決，照文件）。
- **FR-337-06（詢問）：** `switchModelsOnFlag` 為 `false` 且有備援時，互動模式暫停並提供兩個選項：切換到備援模型，或修改提示後重試。`-p`、非 TTY、SDK 無法顯示詢問時，請求以拒絕結束。
  - 首次遇到時，文件會詢問是否之後自動切換，並寫入 `switchModelsOnFlag`。ommd 不實作寫入（OQ-3 裁決）：只讀取設定鍵，改值由使用者以 `/config` 或編輯設定檔完成。
- **FR-337-07（子代理）：** 子代理的請求無法詢問。`switchModelsOnFlag: false` 時，子代理失敗並回傳拒絕訊息；`true` 或未設定時，子代理在備援模型上重跑，主會話模型不變（照文件）。
- **FR-337-08（effort）：** 切換後保留該則請求的 effort（REQ-086 的切換規則）；使用者改模型或重新恢復會話後不再沿用。
- **FR-337-09（通知）：** 互動模式在逐字稿顯示一則切換通知。`-p` 只在 stderr 顯示一行（ommd 自訂）。
- **FR-337-10（Bedrock、Foundry、Agent Platform）：** 第三方供應商的備援模型由 `ANTHROPIC_DEFAULT_*_MODEL` 環境變數指定（照文件）。ommd 的供應商層（REQ-323、REQ-326）支援時再實作，不支援時此條列為不適用。
- **FR-337-11（隱私）：** 切換通知與 log 不得含請求內容，只記類別名稱與模型 ID。

# 非功能需求
- **NFR-337-01：** 偵測到標記後，重跑前不得重送整段請求以外的內容；切換不影響工作目錄、權限規則與工具清單。
- **NFR-337-02：** 對照表與分類邏輯以獨立模組實作，不混入 REQ-174 的 HTTP 錯誤路徑。

# 驗收條件
標記格式未實測（OQ-4 (b)）。下列 AC 中凡需要標記回應的，只能以真實帳號的付費驗收執行，假端點不得作為依據；未觸發標記的部分（設定解析、查表、子代理與 effort 的邏輯）可以用假端點測試。
- **AC-337-01（查表）：** 每個 `主模型 × 類別` 的組合：stub 標記後，重跑請求的 `model` 欄位與對照表相同；表外模型 → 拒絕，請求只送出一次。
- **AC-337-02（續用）：** 切換後的下一則訊息送備援模型；`/model` 改回後送主模型。
- **AC-337-03（`switchModelsOnFlag: false`）：** 互動 PTY：暫停並出現兩個選項；選切換則重跑、選改提示則回到輸入列。`-p`：拒絕，stub 只收到一次請求。
- **AC-337-04（型別錯誤）：** `switchModelsOnFlag: "nope"`：settings 其他鍵（例如權限規則）仍生效，並印出該鍵的錯誤。
- **AC-337-05（子代理）：** 子代理遇標記：`false` → 子代理失敗、主會話模型不變；`true` → 子代理在備援模型完成，主會話不變。
- **AC-337-06（effort）：** 切換後的 effort 與原請求相同；`/effort` 改變後不再沿用。
- **AC-337-07（隱私）：** 切換通知與 `--debug` log 不含請求內容標記字串。
- **AC-337-08（REQ-174 不受影響）：** 5xx 的備援鏈（REQ-174 AC）照常通過，且不觸發本條。

# 相依與部署
- 前置：REQ-174（備援鏈的執行路徑）、REQ-175（允許清單，切換目標必須在清單內）。
- 標記格式實測前不得開工；需先以可控的假端點或真實帳號（PM 上報）取得標記回應的實際格式。

# 不在範圍
- 分類器本身的判定、標記的準確度。
- Fable 系列的 `cryptanalysis` 類別的細節（文件列為獨立段，本 REQ 依表格處理，不另寫條文）。
- `/config` 選單的文字（文件沒有寫出完整選項文字，改以設定鍵為準）。

# 開放問題
- **OQ-1（已裁決，PM 2026-12-25）：** `switchModelsOnFlag` 缺省為互動詢問；`-p` 拒絕。FR-337-05、FR-337-06 依此。
- **OQ-2（已裁決，PM 2026-12-25）：** 照文件，層級為 user、managed、`--settings`；專案層不可覆寫。FR-337-05 依此。
- **OQ-3（已裁決，PM 2026-12-25）：** 不實作首次詢問後自動寫入設定。FR-337-05、FR-337-06 依此。
- **OQ-4（已裁決，PM 2026-12-25）：** 採 (b)：標記格式列為付費驗收項目，需真實帳號。執行費用須經使用者核准，PM 不自行執行。在此之前 SA-400 維持 Blocked。本 REQ 不得以假端點的標記格式作為驗收依據。
- **OQ-5（已裁決，PM 2026-12-25）：** 對照表來源為 CC 2.1.358 文件表格快照，版本記於設定檔註解。PM 核對用的表格見附錄 A。

# 變更紀錄
- 2026-12-25：初版。
- 2026-12-25：PM 採用（f4ef2de4d，SA-400，Blocked）；OQ-1～5 裁決寫入開放問題段；新增附錄 A（對照表快照）。CC 2.1.358 文件巡檢第四輪（changelog UPTODATE v2.1.358）發現：`model-config` 的安全分類器標記切換與 `switchModelsOnFlag` 沒有對應 REQ。設定鍵實測見「實測」一節。

# 附錄 A：對照表快照（CC 2.1.358 文件，2026-12-25 擷取）

來源：https://code.claude.com/docs/en/model-config.md「Automatic model fallback」。PM 核對用，設定檔註解照此填寫版本。

| 主模型 | 網路安全 | 生物 | 密碼分析（cryptanalysis） | LLM 研究（frontier_llm） |
|---|---|---|---|---|
| Fable 5.2 | Opus 4.8 | Opus 5 | Fable 5.1 | Opus 5 |
| Fable 5.1 或 Fable 5 | Opus 4.8 | Opus 5 | 不標記 | Opus 5 |
| Opus 5.6 | Opus 4.8 | Opus 5 | Opus 5.5 | Opus 5.5 |
| Opus 5.5 | Opus 4.8 | Opus 5 | Opus 5 | Opus 5 |
| Opus 5 | Opus 4.8 | 無備援 | 不標記 | 無備援 |
| Sonnet 5.6 | Sonnet 5 | Sonnet 5.5 | Sonnet 5.5 | Sonnet 5 |
| Sonnet 5.5 | Sonnet 5 | 無備援 | 不標記 | Sonnet 5 |

「無備援」：請求以拒絕結束（FR-337-04）。「不標記」：該類別不會標記此模型。表外模型視為無備援（FR-337-03）。密碼分析備援需要 CC v2.1.345 以上（文件）。
