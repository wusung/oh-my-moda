# REQ-282：`/team-onboarding` 團隊上手指南產生

**狀態：** 草案（2026-12-20，SA）

## 功能描述
`/team-onboarding` 分析過去 30 天的會話、命令與 MCP server 使用紀錄，產生一份 markdown 上手指南，讓隊友貼為第一則訊息即可快速設定。

## Claude Code 行為（來源）
- 官方 Commands 文件：「Generate a team onboarding guide from your Claude Code usage history. Claude analyzes your sessions, commands, and MCP server usage from the past 30 days. It produces a markdown guide a teammate can paste as a first message to get set up quickly. For claude.ai subscribers on Team and Enterprise plans, it can also return a share link teammates can open directly in Claude Code」【來源: https://code.claude.com/docs/en/commands（2026-12-20 擷取）】
- 來源屬 changelog 比對以外的官方文件缺口巡檢（README 總表與既有 REQ 皆未列此命令）。

## 使用者故事
作為團隊中先用 ommd 的成員，我希望把自己的使用習慣整理成上手指南給新隊友，減少口頭說明。

## 功能需求 (FR)
FR-282-01：系統必須註冊 `/team-onboarding` 斜線命令。
FR-282-02：系統必須讀取本機過去 30 天的會話紀錄，統計常用斜線命令、skills 與 MCP server。
FR-282-03：輸出一份 markdown 指南，含常用命令、建議安裝的 MCP server／plugin 與設定要點，可直接貼為新會話第一則訊息。
FR-282-04：過去 30 天無會話紀錄時，明確說明資料不足，不得產生空洞指南。

## 非功能需求 (NFR)
NFR-282-01：指南不得包含憑證、檔案內容或對話原文，只含彙總資訊與設定名稱。
NFR-282-02：現有測試（`cargo test --workspace`）必須全綠。

## 驗收條件（可測試）
AC-282-01：有 3 個含 `/code-review` 的會話紀錄時，指南列出 `/code-review` 為常用命令。
AC-282-02：清空會話紀錄後執行，輸出資料不足訊息。
AC-282-03：指南中不含任何 API key 或 token 字樣的值。

## 相依
- REQ-082-insights-command（使用紀錄分析，同類功能）

## 建議里程碑
M3 —— 實際排程由 PM 決定。

## 優先序與規模
- 優先序：P3
- 規模：S

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-082[REQ-082-insights-command] --> REQ-282[REQ-282 /team-onboarding 團隊上手指南產生]
```

## 開放問題（待裁決）
- OQ-1：CC 的分享連結僅限 claude.ai Team／Enterprise，ommd 不適用（moda 平台）；本 REQ 只做 markdown 輸出。
- OQ-2：生成方式沿用 REQ-082 的本機啟發式或改用模型，由 lead 裁決。

## 變更紀錄
- 2026-12-20：新建，官方 Commands 文件缺口巡檢（cc-changelog UPTODATE v2.1.353 後步驟 ③）。
