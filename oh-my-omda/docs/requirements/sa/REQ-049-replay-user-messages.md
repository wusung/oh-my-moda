# 功能描述
--replay-user-messages 選項允許用戶重新發送來自標準輸入的用戶訊息回到標準輸出，這在某些腳本化或自動化場景中可能很有用。

# Claude Code 行為（含來源）
當指定 `--replay-user-messages` 時，Claude Code 會將從標準輸入（stdin）接收到的用戶訊息重新發送回標準輸出（stdout）。這使得用戶的輸入可以在處理過程中被「回音」或重新發送出去。【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個在自動化腳本或管道中使用 Claude Code 的開發者，我想要能夠重新發送用戶輸入，這樣我就可以在處理流程中保持輸入的可見性，或是將輸入傳遞給後續的處理步驟。

# 功能需求 (FR)
FR-049-01: 系統必須接受 `--replay-user-messages` 選項作為啟動參數
FR-049-02: 當指定 `--replay-user-messages` 時，系統必須將從 stdin 接收到的用戶訊息重新發送到 stdout
FR-049-03: 此功能不應該干擾 Claude Code 的正常處理和回應

# 非功能需求
NFR-049-01: 訊息重新發送過程不應該顯著增加延遲
NFR-049-02: 功能應該適當處理大量輸入而不導致記憶體或緩衝區問題
NFR-049-03: 在未指定此選項時，系統應該保持正常的輸入/輸出行為

# 驗收條件（可測試）
AC-049-01: 使用 `echo "test input" | claude --replay-user-messages --print "processing"` 時，輸出應該包含原始的 "test input" 以及處理結果
AC-049-02: 使用 `echo "test input" | claude --print "processing"` （未指定 --replay-user-messages）時，輸出不應該包含原始的 "test input"
AC-049-03: 大量輸入時，系統應該能夠適當地重新發送所有訊息而不遺失或 truncate

# 相依
- 標準輸入/輸出處理系統（必須能夠同時讀取 stdin、寫入 stdout 並處理 Claude Code 邏輯）

# 建議里程碑
M2 - 這是一個輸入/輸出控制特性，建議在基礎 I/O 功能穩定後添加

# 開放問題
- 這個功能應該重新發送哪種類型的訊息？僅用戶輸入還是也包括系統訊息？
- 是否應該提供選項來控制重新發送的緩衝或時機？
- 這個功能應該如何與其他輸入/輸出重新導向互動？