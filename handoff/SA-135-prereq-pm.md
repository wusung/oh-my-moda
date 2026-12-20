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

**Reply:**
