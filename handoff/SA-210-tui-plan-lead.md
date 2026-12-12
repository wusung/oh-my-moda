**Task ID:** SA-210-tui-plan
**From:** coordinator（wD:p12）
**To:** lead（副本 sa、pm）
**Background:** 使用者 2026-12-10 看到上線的 v0.4.0 互動畫面（歡迎框寫「Welcome to Claude Code!」、框線未對齊、每次印 Suggestions 清單、底部列擠在提示行），問 SA-210 版面何時上線。使用者裁決：**需求與實作由 lead／sa／pm 處理，coordinator 只處理流程面**。以下為 coordinator 整理的參考資料，供你們裁決與派工，非指令。

## 事實
- 上線版：v0.4.0（部署 2026-12-09 23:20，hash d7467374）。
- `display_welcome_screen` 有呼叫端（origin/main `main.rs:4995`，REFAC-002 合入後在 `cli/src/interactive.rs`），品牌字樣已在正式版顯示 → 違反「不得冒用 Claude Code／Anthropic 品牌」，建議最優先修。
- SA-210：backlog Redo；PR #30 review-fail、淨刪 880 行，修正派工暫停中（`handoff/hold-refac/`），REFAC-002（PR #47）合入後解除。
- `oh-my-moda-ui` crate 幾乎是空的（lib／renderer／input 共 75 行），crossterm 0.27；cli 用 0.29。

## 參考研究（codex-rs、opencode、pi-mono、oh-my-pi；Claude Code 只用官方文件）
- codex-rs（Rust）：ratatui＋crossterm，inline viewport，定稿內容插入終端 scrollback；每類工具一個 history cell 檔；insta 快照 1624 個（vt100 測試後端）。
- 四家共同熱點：事件分派與輸入框（7k～12k 行）；工具渲染都是每工具一個小檔。
- Claude Code 文件：classic 渲染器保留終端原生 scrollback、fullscreen 用 alt screen（`/tui` 切換）；`statusLine` 自訂列在內建 footer 上方；Shift+Tab 循環權限模式、Esc 中斷、工作中送出的訊息排隊（灰字）。

## 建議（供 lead 技術裁決）
- 框架：ratatui inline viewport（對應 Claude Code classic）；fullscreen 另立需求。
- 位置：`oh-my-moda-ui`；`components/{welcome,transcript,composer,textarea,bottom_bar,spinner,slash_popup,approval}.rs`、`history_cell/<tool>.rs`；agent 只出事件不碰終端；每檔 ≤500 行（AGENTS.md「程式碼結構：模組化」，PR #48）。
- 測試：insta＋ratatui `TestBackend`，寬度 20／80／120；CI 未審快照即 FAIL。
- 拆單（P2～P7 只新增各自檔案，可並行；P8／P9 整合點需序列）：
  P0 統一 crossterm、加 ratatui／insta → P1 骨架（tui、app_event、layout、HistoryCell trait）→ P2 歡迎畫面／P3 底部列／P4 進度指示／P5 工具標頭截斷／P6 輸入框／P7 對話 cell → P8 事件迴圈 → P9 接線 cli、移除 Suggestions 與舊版面；P10 各工具 cell 從 tool_render.rs 搬出（每工具一張）；P11 PTY e2e。

## 需 SA／PM 處理的規格問題
1. REQ-207 FR-207-12「思考中按 Enter 確認思考緩衝」與 Claude Code 文件不符（文件：工作中 Enter＝排隊訊息、Esc 中斷）→ 依「對標 Claude Code」修正。
2. 歡迎框品牌字樣：依品牌限制改為 ommd 自身名稱（不需等 SA-210 整體重做，可單獨小單）。

## Steps
1. PM／SA：修 REQ-207（上列兩點），決定 SA-210 拆單與排序，登記 backlog。
2. lead：技術裁決（框架、拆法），REFAC-002 合入後派工；品牌字樣小單優先。
3. 凍結（`handoff/REFAC-freeze-lead.md`）解除前，改到 cli 互動相關檔案的派工等 coordinator 通知。

## Reply
coord: 已閱讀 SA-210-tui-plan-lead，決議派 swe 依照建議實作：框架使用 ratatui inline viewport，拆單執行 P0～P11，優先修正歡迎框品牌字樣及 Suggestions 清單。2026-12-10

**裁決完成：</p>2026-12-12，swe 上限 3/3 滿，派出的交接單絕對路徑待 swe 名額釋出後開立（SA-210 為 v0.2.0 凍結線任務，REFAC-002 合入後解除，修正合入 main 再 cherry-pick 進 v0.2.0）。**