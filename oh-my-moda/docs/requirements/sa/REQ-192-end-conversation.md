> **狀態：moda 不供應，關閉（2026-12-05）** — PM 依 Lead 裁決（LEAD-OQ-RULINGS-2026-12-05.md §0／§12.3；moda 無 Anthropic Claude 模型，EndConversation 之出現條件無法成立）裁決關閉；backlog 標 Deferred。本檔僅存檔，不排程實作。

# 功能說明

Claude Code 提供內建 **`EndConversation` 工具**：讓模型在極端情況下**結束當前對話**。這是 Anthropic 對「模型福祉」的一項保護措施（與 claude.ai 一致），僅兩種情況可用：

1. 使用者在模型已明確警告且無法導正後，**持續傳送辱罵性訊息**；
2. 使用者**明確要求**結束 session，且在模型確認「是否確定要結束」後再次確認。

一般的挫折、髒話、任務失敗不算；有害內容請求也不行（模型改為拒絕而非結束對話）。

【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取，EndConversation tool behavior 節）】

CC 行為要點：

- **結束後**：session 鎖定；新 prompt 與多數指令回傳 `Claude ended this conversation. Start a new session (or /clear) to continue.`；僅 `/clear`、`/resume`、`/help`、`/exit`、`/feedback` 仍可執行。結束事實寫入 transcript；`/resume` 回復鎖定狀態；歷史**不刪除**。
- **非互動模式 `-p`**：以 `-p` 回復已結束的 session → 錯誤並以 exit code 1 結束（腳本不會誤判為成功）。
- **權限**：工具**永不提示**；PreToolUse hooks **不執行**；deny／ask 規則命名 `EndConversation` 無效；`--disallowedTools` 與 `--tools` 清單無法移除。**例外**：當 deny 規則移除了所有其他工具且同時匹配 `EndConversation`（如 `"*"`）時，CC 連 `EndConversation` 也一併移除——除非有 allow 規則明確命名 `EndConversation`。僅移除其他工具但不匹配 `EndConversation` 的 deny 清單，則保留之。此設計是刻意的：此工具不讀寫任何檔案或資料，且此類保護僅在無法被關閉時成立。
- **subagent**：subagent 永遠拿不到此工具。與主對話共用工具清單的背景任務看得到，但呼叫它不會結束任何 session。
- **出現條件（全部成立才出現）**：
  - 模型：Claude Opus 4.8、Claude Sonnet 5、Claude Fable 5，或同系列後續版本；
  - 表面：互動式終端 session（含 IDE 整合終端機，如 JetBrains plugin）。不含：`-p` 非互動、Agent SDK（TS/Python）、VS Code extension 面板（自帶 CLI）、GitHub Actions、cloud sessions；
  - 啟動模式：非 `--bare`（bare 只載入 shell 與檔案工具）；
  - Provider：Bedrock／Claude Platform on AWS／Google Cloud Agent Platform／Microsoft Foundry／cloud gateway 登入**無此工具**。

omd 現況：無此工具、無 session 鎖定語義、無transcript 結束標記、無對應 exit code 1 語義。ommd 走 moda 端點（非 Bedrock/Vertex/Foundry），模型供應問題需另行確認（見 OQ-1）。

# 使用者故事

作為 ommd 使用者，我希望當對話極端惡化（持續辱罵、或我明確要求結束）時，模型有一個正式、有限的退出機制，而不是無止境地被辱罵；同時我希望這個機制不會被誤觸發、不會卡住 `-p` 腳本、且重開對話即可恢復。

# 功能需求 (FR)

- FR-192-01（工具定義）：新增內建 `EndConversation` 工具。無輸入參數；呼叫即請求結束對話。permission：**不提示**；PreToolUse hooks 不觸發。
- FR-192-02（觸發條件提示）：工具描述中明訂僅限兩種情況（持續辱罵且警告無效／使用者明確要求並確認）；模型若在其他情境呼叫，屬模型行為問題（ommd 不做程式化攔截，對齊 CC）。
- FR-192-03（結束語義）：執行後：(a) 寫入 transcript 一筆結束紀錄（session metadata 標記 `ended_by: model`）；(b) 鎖定 session——之後的使用者輸入回傳固定訊息 `Claude ended this conversation. Start a new session (or /clear) to continue.`，僅 `/clear`、`/resume`、`/help`、`/exit`、`/feedback` 可執行；(c) 歷史保留、不刪除。
- FR-192-04（`-p` 回復）：以 `-p` 回復已結束 session → 印出錯誤訊息並以 exit code 1 結束；不執行任何工具。
- FR-192-05（deny 例外規則）：deny/ask 規則、`--disallowedTools`、`--tools` 對 `EndConversation` 無效；**唯一例外**：deny 規則移除所有其他工具且同時匹配 `EndConversation`（如 `"*"`）→ 連同移除；除非另有 allow 規則明確命名 `EndConversation`。實作須以「若工具清單為空則保留/移除」分支處理。
- FR-192-06（subagent 排除）：subagent（Agent tool）一律不註冊此工具；背景任務與主對話共用工具清單時可見，但呼叫無效（回傳明確錯誤／不結束 session）。
- FR-192-07（出現條件閘門）：僅當全部成立才註冊：(a) 模型為指定型號族（見 OQ-1，對 ommd＝moda 供應的對應 Anthropic 家族模型，旗標化）；(b) 互動終端 session（非 `-p`、非 SDK、非 IDE 內嵌面板、非 CI/cloud）；(c) 非 `--bare`；(d) provider 非 Bedrock／Claude Platform on AWS／Vertex／Foundry／cloud gateway。
- FR-192-08（結束後 TUI 行為）：鎖定後 TUI 顯示最後訊息與鎖定標記；輸入框停用（僅放行 FR-192-03 白名單指令）；`/resume` 選中該 session 時回復鎖定狀態。

# 非功能需求

- NFR-192-01：鎖定判定必須冪等且持久（重啟 ommd 後 `/resume` 仍為鎖定）。
- NFR-192-02：結束路徑不得遺漏 flush session 狀態（transcript、鎖定標記）；寫入失敗時不得半鎖（要嘛完整鎖定＋log，要嘛明確報錯）。
- NFR-192-03：此工具不得出現在任何 tool 清單文件中為「可用工具」以外的額外入口；出現條件不滿足時完全不註冊。

# 非目標（本 REQ 不做）

- 內容審核分類器或辱罵偵測（模型自身判斷，ommd 不介入）。
- 結束後的使用者情緒安撫流程、客服轉接。
- claude.ai 側行為（ommd 無此管道）。
- `/feedback` 的具體實作（既有 REQ 範圍）。

# 驗收條件（可測試）

- AC-192-01：互動 session、符合模型閘門時，模型可見 `EndConversation`；呼叫後 session 鎖定，後續輸入收到固定訊息；`/clear`、`/exit` 仍可用。
- AC-192-02：`-p` 非互動模式 → 工具不出現；無法呼叫。
- AC-192-03：`-p` 回復已結束的 session → stderr 錯誤訊息＋exit code 1，未執行任何工具。
- AC-192-04：`--disallowedTools "EndConversation"` 與 `--tools ""`（空清單）／`"*"` deny 情境：前者保留工具、後者移除工具；明確 allow `EndConversation` 時即使 `"*"` 也保留。
- AC-192-05：PreToolUse hook 對 `EndConversation` 不觸發（hook 計數為 0）。
- AC-192-06：subagent（Agent tool）內無此工具；模型嘗試以等效名呼叫 → 未知工具錯誤。
- AC-192-07：`/resume` 回復已結束 session → 仍鎖定；`/clear` 可開始新 session。
- AC-192-08：不符合模型閘門（非指定家族）／`--bare`／Bedrock provider → 工具不出現。

# 開放問題

- OQ-1【PM】：ommd 由 moda 供應模型——「指定模型家族」閘門如何對應（moda 是否承載 Opus 4.8／Sonnet 5／Fable 5？是否需要 moda 端確認）？若 ommd 暫無對應模型，本 REQ 是否延後？建議：先實作閘門機制（env/config 可關），模型名單由設定注入。
- OQ-2【PM】：ommd 的定位是否涵蓋「模型福祉」類功能？若 PM 裁定不做，本 REQ 關閉。
- OQ-3【Lead】：鎖定標記的儲存位置（transcript sidecar vs session DB）；與 REQ-176 session retention 的互動（鎖定 session 是否豁免清理——不建議，保留現行清理）。
- OQ-4【Lead】：`/feedback` 在鎖定後的可用性依賴 REQ-142（SendFeedback）；若 REQ-142 未實作，鎖定白名單中的 `/feedback` 降級為隱藏。

# 相依

- REQ-001（工具框架）、REQ-006（subagent）、REQ-012／REQ-021（-p 語義、bare）、REQ-142（SendFeedback，選配）、REQ-176（session retention）、REQ-019（`--dangerously-skip-permissions`，不影響此工具）、REQ-116（deny 規則實作位置）。
- 程式碼：`crates/oh-my-moda-agent/src/tool/end_conversation.rs`（新）、session 鎖定狀態（`crates/oh-my-moda-session`）、`/clear`／`/resume`／`/exit` 攔截（`crates/oh-my-moda-cli`）。

# 建議里程碑

待 PM 裁決（視 OQ-1／OQ-2；可能整體延後）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（EndConversation tool behavior 節：兩種合法觸發情況、結束後鎖定訊息與白名單指令、`-p` 回復 exit 1、不提示／hooks 不觸發／deny·ask·--disallowedTools 無效（`"*"` 例外與 allow 覆寫）、subagent 無此工具、出現條件：模型家族＋互動終端＋非 bare＋非 Bedrock/Vertex/Foundry/cloud gateway，2026-12-05 讀取）。ommd 現況：無此工具、無 session 鎖定語義。
- 2026-12-05：PM 裁決關閉（Deferred）：moda 不供應 Anthropic Claude 模型，gate 條件無法成立；OQ-1／OQ-2 隨關閉一併結案；OQ-3／OQ-4（Lead 項）隨關閉失效。依據：handoff/LEAD-OQ-RULINGS-2026-12-05.md §0、§12.3。
