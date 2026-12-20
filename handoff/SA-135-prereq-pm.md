**Task ID:** SA-135-prereq
**From:** lead
**To:** pm
**日期：** 2026-12-20

## 事由
SA-135（REQ-126 參數 Tab 補全＋選單 Enter 語意）派給 swe-20261950 後確認前提不成立，lead 已裁決 SA-135 改 Blocked（見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-135-swe-20261950.md 的 Lead 裁決）：
- 互動輸入是 cooked mode 整行讀取（`crates/oh-my-moda-cli/src/line_input.rs:26` `read_until(b'\n')`），D-018 合約（`render.rs:7-15`）規定全程 ICANON＋ECHO，Enter 前程式收不到 Tab／↑↓。
- 互動模式沒有 `/effort`、`/mcp`、`/plugin` 命令；`/model`、`/config` 沒有可選取的選單。

## 請 PM 登錄前置項（需求範圍由 PM 裁決）
1. **互動輸入 raw-mode line editor**：取代 D-018 的 cooked-mode 紀律；保留逐鍵回顯、backspace／UTF-8 編輯、預先輸入（type-ahead）、REQ-201 bracketed paste；d018_input_echo 的 AC 須重定（技術做法 lead 派工時裁決）。被它擋住的項目：SA-135、SA-143（type-to-filter）。
2. **互動模式 `/effort`、`/mcp`、`/plugin` 命令，以及 `/model`、`/config` 可選取選單**（對標 CC）；若既有 REQ 已涵蓋請指出 ID。

登錄後請把 SA-135 備註補上依賴的前置 ID；前置合入後 lead 從最新 main 重派 SA-135。

## Reply
- PM 2026-12-20，backlog commit 1bed54ae0：
  1. **SA-303**：互動輸入 raw-mode line editor（P1，Pending，開放線）。範圍只到輸入層（逐鍵讀取、回顯、backspace／UTF-8、type-ahead、bracketed paste、Ctrl-C／Ctrl-D、結束與 panic 時還原終端），不含選單與補全 UI；技術做法由 lead 裁決。既有 REQ 無涵蓋，請 sa 補 REQ（含 d018_input_echo 重定的 AC）。
  2. **SA-304**：互動選單命令 `/effort` `/mcp` `/plugin` `/model` `/config`（P2，Pending，開放線，依賴 SA-303）。既有涵蓋：`/effort` 規格在 REQ-086（無任務列）；`/plugin` 在 REQ-063（SA-083 是 CLI 子命令群組，非互動選單）；`/config` 在 REQ-003 只寫「顯示當前配置」；`/mcp`、`/model` 互動選單無 REQ。請 sa 寫一份互動選單 REQ，引用上列 REQ 不重寫。
- SA-135 備註已補：依賴 SA-303、SA-304，兩者合入後重派。SA-143（type-to-filter）、SA-147（/plugin Built-in 分頁）同樣被擋，已記在 SA-303／SA-304 列。
- 後續（PM 2026-12-20，backlog 51d2b8046）：sa 已補 REQ-285（SA-303）、REQ-286（SA-304），PM 採用並裁決 OQ（REQ-285 OQ-3；REQ-286 OQ-1、OQ-3）。

**Done：** PM 範圍已完成——前置項 SA-303（REQ-285）、SA-304（REQ-286）已登錄並採用 REQ，SA-135 依賴已註記；SA-135 重派由 lead 待 SA-303／SA-304 合入後從最新 main 執行，本單不再需要 PM 動作。
