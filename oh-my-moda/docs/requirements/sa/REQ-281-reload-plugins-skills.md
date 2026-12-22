# REQ-281：`/reload-plugins` 與 `/reload-skills` 免重啟重新載入

**狀態：** 草案（2026-12-20，SA）

## 功能描述
`/reload-plugins [--force]` 重新載入所有啟用中的 plugin，套用待生效的變更並回報各元件數量與載入錯誤；若重新載入會改變 MCP 工具集合而使 prompt cache 失效，預設警告並略過，`--force` 才執行。`/reload-skills` 重新掃描 skill 與 command 目錄，回報可用數量與增減數。

## Claude Code 行為（來源）
- 官方 Commands 文件：「/reload-plugins: Reload all active plugins to apply pending changes without restarting. Reports counts for each reloaded component and flags any load errors. When the reload would change which MCP tools are loaded and invalidate the prompt cache, the command warns and skips unless you pass `--force`. Also available in non-interactive mode (`-p`)… / /reload-skills: Re-scan skill and command directories so skills added or changed on disk during the session become available without restarting. Reports how many skills are available and how many were added or removed」【來源: https://code.claude.com/docs/en/commands（2026-12-20 擷取）】
- 來源屬 changelog 比對以外的官方文件缺口巡檢（README 總表與既有 REQ 皆未列此命令）。

## 使用者故事
作為撰寫 plugin 或 skill 的開發者，我希望改完檔案後在同一會話內重新載入，不必重啟 ommd 失去對話。

## 功能需求 (FR)
FR-281-01：系統必須註冊 `/reload-skills`：重新掃描 skill 與 command 目錄，輸出可用總數、新增數、移除數；新增的 skill 立即可用 `/<名稱>` 呼叫。
FR-281-02：系統必須註冊 `/reload-plugins`：重新載入所有啟用中的 plugin，依元件（skills、commands、hooks、MCP servers 等）輸出重新載入數量，並逐項列出載入錯誤。
FR-281-03：重新載入會改變 MCP 工具集合時，`/reload-plugins` 預設輸出警告（說明會使 prompt cache 失效）並略過；帶 `--force` 才執行。
FR-281-04：非互動模式（`-p`）可執行 `/reload-plugins`，但不套用 plugin MCP server 的變更。

## 非功能需求 (NFR)
NFR-281-01：單一 plugin 或 skill 載入失敗不得中止其他項目的載入。
NFR-281-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-281-01：會話中新增 skill 檔後執行 `/reload-skills`，輸出新增數 1，且 `/<新 skill>` 可呼叫。
AC-281-02：修改 plugin 新增一個 MCP server 後執行 `/reload-plugins`，輸出 prompt cache 警告且未載入；加 `--force` 後載入。
AC-281-03：放入一個格式錯誤的 skill，`/reload-skills` 列出該錯誤，其他 skill 仍可用。

## 相依
- REQ-006 skills（skill 探索）
- REQ-063 plugin 命令（plugin 載入）

## 建議里程碑
M2 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-006[REQ-006 skills] --> REQ-281[REQ-281 /reload-plugins 與 /reload-skills 免重啟重新載入]
    REQ-063[REQ-063 plugin 命令] --> REQ-281[REQ-281 /reload-plugins 與 /reload-skills 免重啟重新載入]
```

## 開放問題（待裁決）
- OQ-1：ommd 是否有 prompt cache 失效的判斷依據（moda 端點的快取行為）？若無法判斷，建議 MCP 工具集合有變即警告，由 lead 裁決。

## 變更紀錄
- 2026-12-20：新建，官方 Commands 文件缺口巡檢（cc-changelog UPTODATE v2.1.353 後步驟 ③）。
