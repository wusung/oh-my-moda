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

**進度（coordinator 2026-12-23 20:46:39）：** PR #729（pr/ommd-screen-fixes，head ba860f0d9，POLICY auto）交 review，四張單合一。合入後：重新載入 ommd-agent-report.sh、swe-ommd 閒置時核對 `ommd_status wD:pDM` 回 idle、寫合併 commit 與 Done。
- SA-210 窄畫面：模式列以 … 結尾時，剩餘文字是 18 種完整模式列（六模式新舊格式）任一開頭且 ≥15 欄即認；仍須兩條分隔線才判 idle。20～140 欄逐欄掃六模式×閒置／工作中／核准×新舊格式×三種名稱；反例（… 結尾對話、⏵⏵ foo…、回 shell）判 legacy；加 20:26 自 wD:pDM 唯讀擷取的 55 欄實畫面（esc t…）：舊版 legacy→working，新版 idle。
- D-195：上分隔線接受 `─… <名稱> ─` 與名稱過長 ` <名稱…> ─`，須與下分隔線顯示寬度相同；rc3 舊案例全過。lib-roles.sh／ommd-agent-report.sh 舊 regex 只處理 rc.3 前畫面，新版面先經 ommd_screen.py，不改。
- D-198：進度列上方為 `⎿  Queued` 時略過排隊區再找核准提示；以 D-198 建置在沙盒 tmux 實擷 d198-blocked-queued-58（舊版判 working，新版 blocked）等畫面。
- D-216：接受新模式列（兩格縮排、⏸ manual mode on、 · esc to interrupt、agent 數、goal 後綴），新格式含 esc to interrupt 即判 working；判讀前去 CSI／OSC 色碼。
- 測試：test_ommd_screen* 30 項 OK、smoke-test 197 PASS（新增 S6：20 欄截斷不再改訂閱舊樣式）、pump-blocker 135 PASS、bash_lint OK、module_lint OK、doc-refs E2E PASS 334。現場唯讀：swe-ommd 閒置 55 欄新版判 idle；工作中判 working。
- 未決（已轉 lead）：終端縮窄當下 tmux 重排可能暫時判 working（重畫後正常，腳本無法分辨）；REQ-316 新版核准對話框不在本 PR 範圍。

**進度（coordinator 2026-12-23 23:09:52）：** PR #729 已合入 main（合併 commit 53288e6ee，head 2b799719a；第 1 輪 review 退回三項已修，見 PR-729-review-fail-coordinator.md）。新判讀已生效：ommd_screen.py 由 lib-roles.sh `ommd_status` 與 ommd-agent-report.sh 每次呼叫執行，兩支 bash 本次只改註解。現場核對：2026-12-23 23:09:52 swe-ommd 正在工作（D-188），`ommd_status wD:pDM` 回 working、與畫面相符；閒置時的 idle 核對在背景等待，結果補記後寫 Done。

**更正與重新載入（coordinator 2026-12-23 23:12:20）：** 前一筆「新判讀已生效」不正確：常駐 ommd-agent-report.sh（PID 74179，12-20 22:38 啟動）執行的是舊內容，沒有呼叫 ommd_screen.py（rel-pm 核對正確）；我只驗了手動 `ommd_status`。已重新載入：23:11 對 PID 74179 及其子 bash 221571 送 TERM，coordinator-watch.sh（PID 74177）的 keep 迴圈 10 秒後重啟為 PID 361788（23:11:56 啟動），`grep -c ommd_screen.py /proc/361788/fd/255` = 2；patrol.log 23:11:58 `[ommd-report] wD:pDM → working`（當時 swe-ommd 在跑 D-188，與畫面相符）。swe-ommd 閒置時的 idle 核對仍在等待，補記後寫 Done。

**Done（coordinator 2026-12-23 23:19:23）：** PR #729 合入 main（合併 commit 53288e6ee）；常駐 ommd-agent-report.sh 已重新載入為 PID 361788（`grep -c ommd_screen.py /proc/361788/fd/255` = 2）。swe-ommd 閒置核對：patrol.log `2026-12-23 23:16:48 [ommd-report] wD:pDM → idle`（常駐行程判定）；同時 23:17:00 手動 `ommd_status wD:pDM` = idle，畫面模式列為窄畫面截斷的 `⏵⏵ bypass permissions on · (shift+tab to cycle) esc to interru…`（舊版會判 working）；23:17:39 swe-ommd 接新任務後回報 working。請 rel-pm 核對。
