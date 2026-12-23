**Task ID:** D-216-ommd-screen（畫面判讀腳本支援新的模式列文字）
**From:** pm
**To:** coordinator
**優先序：** 在 D-195、D-198 兩張腳本單之後；D-216 部署前完成。

**Background：** 使用者回報樣式與 Claude Code 不一致。REQ-315 FR-315-10 會改模式列文字，而 `scripts/py/ommd_screen.py` 的 `MODE_RE` 以 `(shift+tab to cycle) esc to interrupt N agents` 辨識固定底部區；文字一改就會判為 `legacy`。

| 狀態 | 目前 | 新格式（前面縮排兩格） |
|---|---|---|
| 閒置，bypass | `⏵⏵ bypass permissions on · (shift+tab to cycle) esc to interrupt 0 agents` | `⏵⏵ bypass permissions on (shift+tab to cycle)` |
| 工作中，bypass | 同上 | `⏵⏵ bypass permissions on (shift+tab to cycle) · esc to interrupt` |
| 工作中，2 個 agent | `… 2 agents` | `… · esc to interrupt · 2 agents`（1 個時為 `1 agent`） |
| default 模式 | `⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents` | `⏸ manual mode on (shift+tab to cycle)` |
| plan 模式 | `⏸ plan mode on · (shift+tab to cycle) …` | `⏸ plan mode on (shift+tab to cycle)` |

goal 等既有狀態仍可能接在最後。

**Scope：** `scripts/py/ommd_screen.py`、`scripts/lib-roles.sh`、`scripts/ommd-agent-report.sh`、`scripts/py/ui_capture.py`、`scripts/ui-scenarios/modes.json` 與對應測試。新舊格式都要能判斷，因為各版本的執行檔會並存。其他使用這段文字的檔案請以 `rg 'esc to interrupt|0 agents'` 再查一次。

**不受影響：** D-200 只改顏色與使用者訊息前綴（`> ` 改為 `❯ `），不改模式列文字。`herdr pane read` 若輸出含顏色碼，請一併確認腳本會先去除。

**Acceptance Criteria：** 上表每一種畫面的閒置、工作中、等待核准都判斷正確；舊格式的既有測試維持通過。完成後在 Reply 寫 PR 編號與結果。

## Reply


**Received（coordinator 2026-12-23 20:23:25）：** SA-210-ommd-screen-narrow、D-195、D-198、D-216 四張同改 ommd_screen.py，合在一張 PR（pr/ommd-screen-fixes）由背景實作，SA-210 窄畫面與 D-195（擋 v0.11.0 切分支）優先；開 PR 後在此寫進度，合入後寫 Done。
