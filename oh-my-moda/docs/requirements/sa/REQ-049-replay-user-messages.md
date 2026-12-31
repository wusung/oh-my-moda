# 功能描述
--replay-user-messages 選項允許用戶重新發送來自標準輸入的用戶訊息回到標準輸出，這在某些腳本化或自動化場景中可能很有用。

# Claude Code 行為（含來源）
當指定 `--replay-user-messages` 時，Claude Code 會將從標準輸入（stdin）接收到的用戶訊息重新發送回標準輸出（stdout）。這使得用戶的輸入可以在處理過程中被「回音」或重新發送出去。【來源: claude --help】{: .claude-help}

此旗標只在 `--input-format stream-json` 與 `--output-format stream-json` 同時指定時有效。CC 2.1.358 實測：`claude -p --replay-user-messages hi` 印 `Error: --replay-user-messages requires both --input-format=stream-json and --output-format=stream-json.`，結束碼 1。CC CLI reference（`cli-reference.md`）寫法相同。

# 使用者故事
作為一個在自動化腳本或管道中使用 Claude Code 的開發者，我想要能夠重新發送用戶輸入，這樣我就可以在處理流程中保持輸入的可見性，或是將輸入傳遞給後續的處理步驟。

# 功能需求 (FR)
FR-049-01: 系統必須接受 `--replay-user-messages` 選項作為啟動參數
FR-049-02: `--input-format stream-json` 與 `--output-format stream-json` 同時指定時，系統必須把從 stdin 收到的用戶訊息以事件形式送回 stdout
FR-049-04: 缺任一格式時，系統必須在送出模型請求前以錯誤訊息拒絕，結束碼非 0
FR-049-03: 此功能不應該干擾 Claude Code 的正常處理和回應

# 現況（ommd 缺口）
- text 模式也重播：`-p` 把讀到的 stdin 原樣印回（`commands/default.rs` 的 `read_stdin_replay`），互動模式在 stdin 非 TTY 時也印（`interactive.rs`）。CC 兩種情況都不適用。
- stream-json 的回送事件已有（`print_stream.rs`、`stream_input.rs`）。
- 輸出 1 MB、讀端提早關閉（`| head -c 100`）時，帶此旗標會 panic `Broken pipe`、exit 101（`handoff/REDO-rootcause-20261231-triage.md`，未定位行號，本次未重測）。

# 非功能需求
NFR-049-01: 訊息重新發送過程不應該顯著增加延遲
NFR-049-02: 功能應該適當處理大量輸入而不導致記憶體或緩衝區問題
NFR-049-03: 在未指定此選項時，系統應該保持正常的輸入/輸出行為

# 驗收條件（可測試）
AC-049-01: `-p --input-format stream-json --output-format stream-json --verbose --replay-user-messages`，stdin 送一則用戶訊息 → stdout 有該訊息的回送事件與處理結果
AC-049-02: 同上但不加 `--replay-user-messages` → stdout 沒有回送事件
AC-049-04: text 模式（`-p --replay-user-messages hi`）→ stderr 說明需要兩個 stream-json 格式，結束碼非 0，沒有模型請求
AC-049-03: stream-json 模式大量輸入時，回送的訊息不遺失、不截斷

# 相依
- 標準輸入/輸出處理系統（必須能夠同時讀取 stdin、寫入 stdout 並處理 Claude Code 邏輯）

# 建議里程碑
M2 - 這是一個輸入/輸出控制特性，建議在基礎 I/O 功能穩定後添加

# 開放問題
- 這個功能應該重新發送哪種類型的訊息？僅用戶輸入還是也包括系統訊息？
- 是否應該提供選項來控制重新發送的緩衝或時機？
- 這個功能應該如何與其他輸入/輸出重新導向互動？

# 變更紀錄
- 2026-12-31：依 CC 2.1.358 實測與 REDO 根因分析，限定旗標只在 stream-json 輸入加輸出時有效；修訂 FR-049-02、AC-049-01～03，新增 FR-049-04、AC-049-04 與現況。
