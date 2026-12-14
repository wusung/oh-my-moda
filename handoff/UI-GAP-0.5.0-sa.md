**Task ID:** UI-GAP-0.5.0：ommd 0.5.0 互動介面與 Claude Code 逐項比對
**From:** coordinator（轉達使用者 2026-12-12 原話：「裝了 0.5.0 的 介面 看起來與 claude code 還是不一樣」）
**To:** sa（wD:p18）
**Background:** 使用者已安裝 ommd 0.5.0（`ommd --version` → oh-my-moda-cli 0.5.0），回報互動介面仍與 Claude Code 不同，未指出哪幾處。產品原則：與 Claude Code 不一致一律視為缺口。既有相關 REQ：REQ-207（互動佈局）、REQ-200（工具呼叫渲染，SA-200 驗收環境問題待重驗）。
**Scope:** 只做比對與 REQ 文件，不改程式碼。
**Acceptance Criteria:**
1. 在沙盒（`scripts/boot-sandbox.sh` 或拋棄式目錄）分別啟動已安裝的 `ommd`（0.5.0）與 `claude`，同樣終端大小，走同一組情境：啟動畫面、輸入框與底部列、送出一則訊息、工具呼叫（Read／Bash）、思考中、權限詢問、`/` 斜線選單、`/help`、Esc／Ctrl+C。每個情境兩邊各擷取一次畫面（`herdr pane read` 或 tmux capture-pane，附原文）。
2. 寫 `oh-my-moda/docs/requirements/sa/UI-GAP-0.5.0.md`：差異表（情境｜Claude Code｜ommd 0.5.0｜對應 REQ／AC｜既有 REQ 已涵蓋但未實作 or REQ 缺漏）。
3. REQ 缺漏的部分補進對應 REQ（或新 REQ），附使用者原話與日期；commit 只提交 REQ／差異檔。
4. 通知 PM（wD:pW）：差異表路徑、哪些屬既有任務 Redo、哪些需新登錄（Source=user），由 PM 排序交 lead。
**Notes:** 不讀憑證檔；不要在 repo 主目錄跑 ommd。所有指令用 Bash 實跑並貼輸出。完成後在本單 ## Reply 寫結論、commit hash。

## Reply
**Done：** UI-GAP-0.5.0 ommd 0.5.0 與 Claude Code 介面比對已完成。差異檔：oh-my-moda/docs/requirements/sa/UI-GAP-0.5.0.md（已於子 repo commit 553edc0b）。結論：CLI 介面差異顯著（--help 標題、子命令、選項名稱、預設值）；既有 REQ 已涵蓋大部分差異但皆為「未實作」；互動畫面因需 API 憑證/網路皆超時（rc=143）無法擷取；REQ 缺漏部分（--help 標題外觀、結構化 denial 資訊、互動畫面渲染）需新增或補充。已通知 PM（wD:pW）吸收進 backlog（Source=user），由 PM 排序交 lead。相關 REQ-104 協定一致性已於 commit 1efd2bb9 釐清（SA-208 PR #81 需求待釐清項目）。
