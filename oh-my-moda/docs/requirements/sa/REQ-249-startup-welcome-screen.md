# REQ-249：startup welcome screen（啟動畫面／歡迎框對齊 Claude Code）

**狀態：** 草案（2026-12-12，SA）；FR-249-04 依 PM 裁決修訂（2026-12-22）

## 功能描述
ommd 互動模式啟動時的歡迎畫面與輸入列需與 Claude Code 的互動模式啟動畫面在行為與外觀上對齊，包括：啟動前純文字 warning 與 Session／版本號／help 提示、歡迎框標題與版權歸屬、啟動時不印建議清單、輸入列與 footer 佈局、狀態列資訊（esc to interrupt、agents 計數）。

## Claude Code 行為（來源）
- 官方文件未發布「啟動畫面／歡迎框」的詳細 UI 規格（標註「未證實：歡迎框與建議清單的精確佈局規格」）。
- 可觀察行為（以沙盒中 `ommd --session-id ... --permission-prompts auto` 啟動觀察，2026-12-12）：
  1. 啟動前印純文字 warning 與 Session／版本號／Type /help 三行。
  2. 歡迎框標題為「Welcome to Claude Code!」（應為 ommd 自己的產品名稱）。
  3. ommd 啟動時印出編號建議清單（1. /help … 6. Show me the recent changes）。2026-12-12 觀察時浮在歡迎框右側；v0.10.0-rc.1 仍會印出（docs/acceptance/SA-210.md #7）。CC 2.1.355 實測（2026-12-22，隔離 HOME、tmux）啟動時沒有這份清單。
  4. 輸入列與 footer 擠在同一行，閒置時仍顯示「esc to interrupt N agents」。
- 來源：螢幕擷圖（SA-206-swe-ommd worktree）、`ommd --help`（version line）、`claude --help`（--permission-prompts 語意）。

## 使用者故事
作為開發者，我希望 ommd 啟動時的歡迎畫面清楚標示為 ommd（而非 Claude Code）、佈局整齊（沒有多餘的建議清單、輸入列與 footer 不重疊）、並顯示正確的會話與版本資訊，這樣我才能確認自己正在使用 ommd 並獲得正確的操作提示。

## 功能需求 (FR)
FR-249-01：ommd 互動模式啟動前，應印出純文字 warning 與 Session／版本號／Type /help 三行資訊。
FR-249-02：歡迎框標題應使用 ommd 自己的產品名稱，不得顯示「Welcome to Claude Code!」。
FR-249-03：歡迎框右邊框不得錯位（寬度計算需正確，邊框對齊）。
FR-249-04：啟動時不得在輸入框外印出建議清單，不論位置、有無編號。建議的呈現方式依 REQ-207 FR-207-07。（2026-12-22 PM 裁決修訂；原文允許在歡迎框下方列出編號建議。）
FR-249-05：輸入列與 footer 不得擠在同一行；閒置時「esc to interrupt N agents」應於狀態列獨立顯示，不與輸入列重疊。
FR-249-06：`--permission-prompts` 旗標行為應與 `--permission-mode` 對齊（詳見 REQ-152，本 REQ不重複定義，僅註記關聯）。

## 非功能需求 (NFR)
NFR-249-01：啟動畫面渲染不得阻塞 CLI 啟動，首次互動可用時間不得超過 2 秒。
NFR-249-02：現有測試（`cargo test --workspace`）必須全綠；本 REQ 之實作不得破壞現有功能。
NFR-249-03：所有 UI 文字（歡迎標題、footer）應可透過設定或資源檔覆寫，以支援 ommd 品牌化。

## 驗收條件（可測試）
AC-249-01：`ommd --session-id 11111111-1111-4111-8111-111111111111 --permission-prompts auto` 啟動後，標準輸出前三行應包含純文字 warning、Session 資訊、版本號，第四行為「Type /help for available commands」。
AC-249-02：歡迎框標題不得包含「Claude Code」，應為 ommd 相關名稱。
AC-249-03：歡迎框右邊框與左邊框寬度一致，不得出現邊框錯位（寬度計算正確）。
AC-249-04：以 PTY 啟動互動模式，等到輸入列出現、尚未輸入時擷取畫面與捲動緩衝區 → 沒有 `Suggestions` 標題，也沒有 `1. /help` 等建議項目；直接按 Enter 後仍然沒有。FR-249-01 的 `Type /help for available commands` 不算建議清單。
AC-249-05：輸入列與 footer 分列不同行；閒置狀態下「esc to interrupt 0 agents」顯示於狀態列，不與輸入列重疊。

## 相依
- REQ-153-permission-model.md（權限模型，提供 --permission-prompts / --permission-mode 基礎；關於 FR-249-06）
- REQ-002-permission-mode.md（permission mode 基礎功能）
- REQ-207-interactive-layout.md（FR-207-07 建議清單行為，為正本）

## 建議里程碑
M2 — UI 對齊屬次要功能，實際排程由 PM 決定。

## 優先序與規模
- 優先序：P2
- 規模：M

## 依賴關係圖（Mermaid）
```mermaid
graph TD
    REQ-002[REQ-002 permission mode] --> REQ-153[REQ-153 permission model]
    REQ-153 --> REQ-249[REQ-249 startup welcome screen]
```

## 開放問題（待裁決）
- OQ-1：歡迎框標題應使用什麼產品名稱（oh-my-moda／ommd／其他）？
- OQ-2：Suggestions 建議清單的編號是否應固定，還是可隨上下文變動？——**已關閉（PM 2026-12-22）**：以 REQ-207 FR-207-07 為準，任何時機都不印編號建議清單，包括啟動時。
- OQ-3：「esc to interrupt N agents」中的 agents 計數如何取得（與 subagent 系統整合時需更新）？

## 變更紀錄
- 2026-12-12：新建，根據 SA-206-swe-ommd worktree 啟動畫面擷圖與 `ommd --help` 觀察，定義啟動畫面／歡迎框對齊需求；標註歡迎框 UI 規格為「未證實」；FR-249-06 關聯 REQ-152，不重複定義。
- 2026-12-22（SA；PM 裁決，見 docs/acceptance/SA-210.md）：FR-249-04、AC-249-04 改為啟動時不印建議清單，解決與 REQ-207 FR-207-07 的衝突；更新現況；OQ-2 關閉。
- 2026-12-23（SA；PM 派工 /home/ubuntu/Workspace/oh-my-moda/handoff/V080-spec-clarify-sa.md 第 12 項）：AC-249-01 範例的 `--session-id` 改為 UUID。
