# 功能說明
**狀態：作廢（PM 2027-01-01）。** Claude Code 已移除 `SendFeedback` 工具與草稿佇列（sa f441b9fd5），不實作；下文僅供查閱。
Claude Code 2.1.247 起新增 `SendFeedback` 工具：當會話中發生問題時，Claude 可以草擬一份回饋報告（feedback report），供使用者在 `/feedback` 中檢閱後送出；使用者可用 `feedbackDrafts` 設定將此功能關閉。本 REQ 規範 ommd 對應的「模型主動起草回饋報告」行為。

# Claude Code 行為（來源）
Claude Code changelog，2.1.247（2026-08-26），Added 節，逐字原文（行內 code 的換行已正規化）：

> Added the
> SendFeedback
> tool: when something goes wrong in a session, Claude can draft a feedback report for you to review and send from
> /feedback
> (turn off with the
> feedbackDrafts
> setting)

【來源: https://code.claude.com/docs/en/changelog（2.1.247, 2026-08-26）】

補充脈絡（不改寫來源語意）：
- 來源只明示三件事：(1) 有名為 `SendFeedback` 的工具；(2) 觸發時機是「會話中出了問題」時由 Claude 發起；(3) 成品是「草稿」，使用者在 `/feedback` 中檢閱後自行送出；`feedbackDrafts` 設定可關閉整個功能。
- 來源未說明：`SendFeedback` 的工具 schema／參數、「出了問題」的判定標準（由模型自行判斷？由錯誤事件觸發？）、草稿內容的組成（含 transcript 節錄？環境資訊？）、草稿是否寫入 transcript、`feedbackDrafts` 的型別與預設值（boolean？預設 true 嗎？）、`/feedback` 如何呈現草稿（預填表單？草稿清單？）、草稿是否跨會話保存、送出端點與去識別化處理。列為開放問題，不自行發明。
- `/feedback` 本身為既有內建命令（PARITY-claude-code.md 列於內建命令清單）；本 REQ 只規範「草稿的產生與交接」，不重新定義 `/feedback` 的送出管道。
- 本功能與 REQ-114（Code Mode）無關；REQ-114 僅提及 `/feedback` 為回饋管道，未規範草稿工具。
- 草稿必須經人工檢閱後才送出：這是來源明示的唯一硬性邊界（"for you to review and send"），任何繞過檢閱直接送出的實作都偏離來源。

# 使用者故事
作為在會話中遇到異常（錯誤輸出、工具失敗、行為不符預期）的使用者，我希望 Claude 在問題發生時主動幫我整理一份回饋草稿，我只需要在 `/feedback` 中檢閱、刪改敏感內容並送出，而不是自己從頭回憶並填寫回饋表單。

# 功能需求 (FR)
- FR-142-01：ommd 必須提供模型可呼叫的 `SendFeedback` 工具；當模型判斷會話中發生問題時，得以呼叫此工具產生一份回饋草稿。
- FR-142-02：草稿不得被自動送出；`SendFeedback` 的執行結果必須引導使用者前往 `/feedback` 檢閱草稿，送出與否由使用者決定。
- FR-142-03：ommd 必須提供 `feedbackDrafts` 設定；設為關閉時，`SendFeedback` 工具不得出現在模型可用的工具清單中，模型亦不得透過其他路徑起草回饋報告。
- FR-142-04：草稿內容必須可完整呈現給使用者檢閱（不可僅存於內部狀態而無法查看）；草稿中引用的對話內容必須可追溯到來源（不得捏造會話中不存在的錯誤或步驟）。
- FR-142-05：使用者選擇不送出時，草稿必須可被捨棄且不留下任何外部副作用（不發送任何網路請求）。
- FR-142-06：`SendFeedback` 的呼叫與草稿產生必須記錄於本地會話紀錄中（含時間戳），以便事後稽核；不得記錄任何已送出的內容以外的額外資料。

# 非功能需求
- NFR-142-01：草稿不得包含明顯敏感資料（如對話中出現的 API key、token、密碼）之原文，除非使用者在檢閱畫面明確保留；具體過濾機制列為開放問題。
- NFR-142-02：`feedbackDrafts` 為 false 時，功能必須完全停用（工具不可見、無任何背景動作），不得僅以「不顯示」但保留呼叫路徑。
- NFR-142-03：草稿產生不得顯著增加會話延遲；草稿組裝為本地操作，不應阻塞使用者當前輪次（可於輪次結束後產生）。
- NFR-142-04：不得因 `SendFeedback` 的存在而改變既有會話行為；未發生問題時模型不應被誘導呼叫。

# 驗收條件（可測試）
- AC-142-01：模擬一個工具連續失敗的會話，模型呼叫 `SendFeedback` → ommd 產生一份草稿且使用者可在 `/feedback` 中看見、編輯、選擇送出或捨棄；送出前無任何網路請求發出。
- AC-142-02：設定 `feedbackDrafts: false` 後，模型工具清單中不含 `SendFeedback`；模型嘗試以其他方式起草回饋時無專用通道（行為與未實作本功能一致）。
- AC-142-03：使用者在 `/feedback` 中刪除草稿內含的某段內容後送出，收到的回饋內容不含已刪除段落。
- AC-142-04：草稿中引用的錯誤訊息與會話 transcript 中實際出現的內容一致（可抽查比對）。
- AC-142-05：選擇不送出後，網路層無任何對外請求；會話紀錄中僅有一筆草稿產生紀錄。

# 開放問題（待確認，不自行決定）
- `feedbackDrafts` 的型別（boolean？）與預設值（來源未明示；若 ommd 對齊來源，預設值如何決定）。
- 「會話中出了問題」的判定由誰負責：純模型自主判斷，或有事件觸發（如工具連續失敗、hook 失敗）？
- 草稿的內容組成與長度上限；是否包含 transcript 節錄、環境資訊、版本資訊；敏感資料的偵測／遮蔽策略。
- `/feedback` 與草稿的銜接形式：預填表單、草稿列表、還是一次性提示？草稿未處理（既未送出也未捨棄）時的保留時間。
- 草稿是否跨會話保存；多草稿並存時的管理方式。
- 送出端點與去識別化：草稿送出走既有 `/feedback` 管道，還是獨立端點？
- 草稿是否寫入 transcript（UI 可見的訊息流）或僅為側邊狀態。
- 非互動（`-p`）模式下 `SendFeedback` 是否可用（無 `/feedback` 可供檢閱時如何處理——禁止自動送出的約束如何落地）。

# 相依
- PARITY-claude-code.md（`/feedback` 已列入內建命令清單；本 REQ 不重複定義 `/feedback`）
- REQ-114-code-mode.md（僅引用其 `/feedback` 提及，無直接依賴）
- REQ-083-theme-command.md 等 REQ 無關。設定系統：REQ-022-config.md（`feedbackDrafts` 設定鍵的落地位置）

# 建議里程碑
M2 — 範圍小、與 `/feedback` 相鄰的單點功能；實際排程由 PM 依 backlog 決定。

# 上游已移除（sa 2027-01-01，SA-151）

- 官方 tools-reference：「Claude-drafted feedback was removed on December 7, 2026, along with its SendFeedback tool, draft cards, and `/feedback` queue.」`/feedback` 改由使用者自己撰寫；舊草稿留在 `~/.claude/feedback/drafts/`，依 `cleanupPeriodDays` 清理。
- CC 2.1.358 實測（`docs/architecture/SA-151/`，API 金鑰、自訂 base URL、斷網）：`-p` 工具清單無 `SendFeedback`（開關 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` 與 `feedbackDrafts` 各值皆同），呼叫回「No such tool available」。設定鍵 `feedbackDrafts` 仍接受 `notify`／`quiet`／`off`；其他值使整份 settings 檔不載入。
- **建議（待 pm 裁決）：** 本 REQ 整份作廢、SA-151 關閉（對標 CC＝不做）；`/feedback` 另依 CC 現行行為處理。
