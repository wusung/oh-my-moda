# PROC：review 流程停住無人處理（使用者 2026-12-25「review workflow 還有突然停下來沒有做事的 issue」）

2026-12-25 16:41 觀察：
1. coordinator-watch.sh（wD:p2H）已結束、分頁停在 shell，patrol.log 最後一筆 16:31；期間無 review／合併推進。結束原因未查明。chat coordinator 16:42 重啟。
2. 本機已修好的 PR head 沒人推（#818 兩次，各約 1 小時）。

要做：查 watchdog 結束原因；加結束後自動重啟或存活告警（事件／≥5 分鐘備援）；「PR 分支本機領先遠端逾 10 分鐘」列入推進器稽核並通知能推的人。

## Reply

### Reply（coordinator 2026-12-25 16:50，第一階段：唯讀調查；實作待 #818 合併）

**停住的事實（patrol.log）：** 最後一筆 16:31:02（批次暫停）→ 下一筆 16:41:45（push pr/no-release）；16:41:53 才出現 `[files] watch-files 啟動`。16:31～16:41 之間無任何 watch 記錄。

**程式碼面（scripts/coordinator-watch.sh）：**
- `keep()` 只包住 watch-files、event-watch（files／herdr）、quota-watch、ommd-agent-report：子程序結束會記「結束（exit N），10s 後重啟」。
- 主程序本身沒有監督者。pump runner（背景子殼）與 patrol 迴圈（前景）不在 keep 內；主程序若被信號殺死，`trap kill 0` 只在 EXIT／INT／TERM 時執行，SIGKILL／SIGHUP（分頁或 shell 關閉）不會留任何 log。
- pump_once 的逾時是 PUMP_MAX=1200 秒，16:31 到 16:41 只有 10 分鐘，逾時記錄不會出現，故不是 pump 逾時所致。

**已排除：** pump 逾時（時間不足 1200 秒）；keep 內子程序結束（無「結束」記錄）。
**未能判定：** 主程序停止的確切信號來源。docs/coordination/incidents.md 2026-12-06 同類事件也是「watchdog 未啟動、無紀錄」，與目前的推論一致，但兩者都沒有直接證據。

**要判定需要：** 16:31～16:41 的 herdr watchdog 分頁狀態（若分頁仍在但 shell 已回到提示字元，代表主程序結束而非 hang）；系統 journal 中同時段的 SIGHUP／OOM 記錄。

**實作設計（#818 合併後做）：**
1. 自動重啟：在 coordinator-watch.sh 外層加一層監督（例：`while :; do coordinator-watch.sh inner; log watch "主程序結束（exit $?），10s 後重啟"; sleep 10; done`），結束原因寫入 patrol.log，不再無聲消失。
2. 存活告警：patrol.log 最後一筆距今 ≥5 分鐘即由既有備援通知 coordinator（事件＋≥5 分鐘備援原則）。
3. 未推送稽核：pump 的工作歸屬稽核新增「pr/* 本機 HEAD 領先 origin 逾 10 分鐘」判定，結果列入 WORKAUDIT 並通知能推的人（coordinator，pr-open.sh 僅 coordinator 可執行）。

**需注意：** memory project-retire-watchdog 記錄使用者 2026-12-12 決定 watchdog 最終移除，且「設計先交使用者確認再實作」。第 1 點是補丁，第 3 點是新稽核職責；實作前請使用者確認 watchdog 是否仍保留。

**本輪未改任何程式。** #818 目前 OPEN（head 534f526a0，review 進行中）。

**進度（coordinator 2026-12-25 18:30）：** 調查結果與設計已寫入本單 Reply。#818 已合併，實作仍待使用者確認 watchdog 是否保留（project-retire-watchdog 的決定）。未寫 Done。

### Reply（coordinator 2026-12-25 20:10，第二階段：設計結論，尚未實作）

- 自動重啟不能放在 coordinator-watch.sh 內：主程序被 SIGKILL／SIGHUP 時，腳本自己來不及重啟，也留不下 log（16:31 事件即此類）。
- 建議：存活監看放在主程序之外，例如 cron（每 5 分鐘）檢查 patrol.log 最後一筆是否 ≥5 分鐘，逾時就重啟 watchdog 分頁並寫 log；cron 是 Claude Code 原生機制之外的最小補丁，符合 project-retire-watchdog 的「只補 CC 做不到的」原則。
- 未推送稽核：pr/* 本機 HEAD 領先 origin 逾 10 分鐘 → 列入工作歸屬稽核並通知 coordinator；可在 pr_pump／work_audit 加判定，屬流程面小改。
- 需要確認：同意以 cron 做存活監看（不採 systemd 常駐、不改 hooks／settings）後，我開 PR 實作。未寫 Done。

**進度（coordinator 2026-12-25 20:50）：** 設計結論已寫入本單 Reply（第二階段）：存活監看用 cron 放在主程序之外；未推送稽核列為 pr_pump／work_audit 小改。待使用者確認 cron 方案後實作；未寫 Done。
