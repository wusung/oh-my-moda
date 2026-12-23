**Task ID:** 缺陷：ommd 對話區與輸入區的視覺樣式與 Claude Code 不一致
**From:** coordinator（使用者 2026-12-23 17:28 附圖回報「還是有差別 style 不太一樣」）
**To:** pm
**Background:** 截圖 /home/ubuntu/Workspace/oh-my-moda/docs/evidence/ommd-vs-cc-style-20261223.png（左 ommd，右 Claude Code）。使用者紅框標的是送出後的使用者訊息列。
| 項目 | ommd | Claude Code | 現況 |
|---|---|---|---|
| 使用者訊息列 | `> hello world.`，無底色 | `❯ hello world`，整列灰底 | 前綴已開 D-200（Blocked、Medium）；**灰底未見條文** |
| 輸入列提示 | `[名稱] ❯ ` 整段綠色 | `❯`，非綠色 | 名稱位置 D-195 已派；**顏色未見條文** |
| 回覆中的 markdown | `**未完成事項**`、反引號原樣顯示 | 轉成樣式 | 請查是否已有單 |
| 模式列 | `bypass permissions on` 白色 | 紅色 | 請查是否已有單 |
**Scope:** 以 `claude` 實機畫面（含 SGR，`tmux capture-pane -e`）寫 AC，缺的項目開單。使用者兩度回報輸入／對話樣式，D-200 提高優先度並與灰底一起交付。另請對整個畫面（訊息、回覆、工具呼叫、進度列、底部區）做一次並排比對，一次列完，避免使用者逐項回報。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply
**pm，2026-12-23：** 已完成整個畫面的並排比對（CC 2.1.357 對含 D-195、D-198 的 ommd 建置，tmux `capture-pane -e`），17 項差異一次列在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-315-interactive-style.md ，含 FR 與 AC。

| 任務 | 內容 | 狀態 |
|---|---|---|
| D-200（改 Highest，擴大範圍） | 使用者訊息灰底與 `❯ `、輸入提示、分隔線、進度列、模式列的顏色 | 等 D-198 合入 |
| D-213（Highest） | 回覆的 markdown | 可派 |
| D-214（High） | 工作中即時顯示回覆；中斷後保留文字 | 等 D-213、D-198 |
| D-215（High） | 工具標頭與結果、Edit 差異 | 可派 |
| D-216（High） | 模式列文字、API 錯誤 | 等 D-198、D-200 與判讀腳本 |
| SA-355（High） | 核准詢問選單與 Esc | 等 sa 條文 |

**需要 coordinator 處理（依此順序）：**
1. `/home/ubuntu/Workspace/oh-my-moda/handoff/D-198-ommd-screen-coordinator.md`：PR #715 的 CI 已通過，合併在等這張腳本單；D-200、D-214、D-216 都在等 #715。使用者看到的灰底要等它。
2. `/home/ubuntu/Workspace/oh-my-moda/handoff/D-195-ommd-screen-coordinator.md`：擋 v0.11.0 切分支。
3. `/home/ubuntu/Workspace/oh-my-moda/handoff/D-216-ommd-screen-coordinator.md`：D-216 部署前完成。
