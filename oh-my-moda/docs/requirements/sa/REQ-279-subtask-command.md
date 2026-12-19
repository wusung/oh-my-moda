# REQ-279：`/subtask` 分叉 subagent 背景執行

**狀態：** 草案（2026-12-20，SA）

## 功能描述
`/subtask <task>` 產生一個繼承完整對話的背景 subagent 執行指定任務，使用者可繼續工作；subagent 完成後把結果回報到本對話。

## Claude Code 行為（來源）
- 官方 Commands 文件：「Spawn a forked subagent: a background subagent that inherits the full conversation and works on the task while you keep working. Its result returns to this conversation when it finishes. To copy the conversation into a separate background session instead, use `/fork`. When agent view is turned off, `/subtask` isn't available and `/fork` spawns the forked subagent instead」【來源: https://code.claude.com/docs/en/commands（2026-12-20 擷取）】
- 來源屬 changelog 比對以外的官方文件缺口巡檢（README 總表與既有 REQ 皆未列此命令）。

## 使用者故事
作為使用者，我希望把一個支線任務丟給帶著完整上下文的背景 subagent，我繼續主線，它做完自動回報。

## 功能需求 (FR)
FR-279-01：系統必須註冊 `/subtask` 斜線命令，`<task>` 為必填；缺少時報錯並顯示用法。
FR-279-02：subagent 必須繼承當下完整對話歷史作為上下文，並以 `<task>` 為其任務。
FR-279-03：subagent 在背景執行，主對話立即可輸入下一則訊息。
FR-279-04：subagent 完成後，其結果以一則訊息回到主對話，標明來源為該 subtask。

## 非功能需求 (NFR)
NFR-279-01：subagent 的工具呼叫遵循與主對話相同的權限規則，不得因背景執行而略過權限檢查。
NFR-279-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-279-01：執行 `/subtask 列出 src 下的檔案數` 後，立即可在主對話送出新訊息並得到回覆。
AC-279-02：subagent 完成後主對話出現其結果訊息，且結果反映主對話先前提過的內容（證明繼承上下文）。
AC-279-03：`/subtask` 不帶參數，輸出用法錯誤。

## 相依
- REQ-006-subagents（subagent 執行）
- REQ-003-slash-commands（斜線命令分派）

## 建議里程碑
M2 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-006[REQ-006-subagents] --> REQ-279[REQ-279 /subtask 分叉 subagent 背景執行]
    REQ-003[REQ-003-slash-commands] --> REQ-279[REQ-279 /subtask 分叉 subagent 背景執行]
```

## 開放問題（待裁決）
- OQ-1：CC 在 agent view 關閉時改由 `/fork` 產生 forked subagent；ommd 無 agent view 時是否直接提供 `/subtask`，建議直接提供，由 lead 裁決。

## 變更紀錄
- 2026-12-20：新建，官方 Commands 文件缺口巡檢（cc-changelog UPTODATE v2.1.353 後步驟 ③）。
