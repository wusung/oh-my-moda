**Task ID:** REGRESS-b192613bb（驗收回歸：已驗收功能在部署 b192613bb 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 b192613bb（/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-f6c832a19.md 中為 PASS 或未列）：D-036 D-123 D-160 SA-067 SA-196。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b192613bb.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-b192613bb-<swe>` 會自動 cherry-pick 到部署 b192613bb 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`。

## Reply

**rel-triage（2026-12-23 09:26）：v0.9.0-rc.9 沒有發現產品退步，不出 rc.10。**

**不需修：** 新列的 5 項都不是 rc.9 造成，不派 rel-swe。rc.8 到 rc.9 的產品改動只有 D-164（scratchpad）與 D-165（purge），兩支驗收腳本在本輪都通過（41 PASS、36 PASS）。

| 項目 | 失敗點 | 判定 | 依據 |
|---|---|---|---|
| D-160 | #6、#7 | 不適用本版 | 腳本第 5 行註明這兩條只適用 v0.8.0 的文字選項，v0.9.0 起改用選單。rc.8 同樣 FAIL。本輪 #6 的畫面顯示選單正常，選 2 後切到 Manual，之後的 Bash 有詢問 |
| SA-067 | AC-067-03 | 既有缺口，D-099 | rc.8 同樣 FAIL |
| D-036 | 只有 HOME-GUARD | 外部改動，不是測試或產品 | 功能 13 PASS、0 FAIL。coordinator 於 07:45:25 改 `~/.ommd/settings.json`，07:47:04 被守門比對到 |
| D-123 | 只有 HOME-GUARD | 同上 | 功能 40 PASS、0 FAIL。coordinator 於 07:58:05 改同一檔，07:58:15 被守門比對到 |
| SA-196 | G7 AC-196-07 | 計時，機器負載高 | 本輪只跑到 933 回合就到時間。09:19 持鎖單獨重跑同一執行檔：21 PASS、0 FAIL，工具 999 次後正常收尾；耗時 297 秒，負載 43～63 |

**另與同線 rc.8（a10d154f3）逐項比對**（報告以 v0.8.0-rc.20 為基準，可能少報）：
- 多出 SA-082（#4b、#5a～#5c）、SA-083（#2b、#2c、#4b）、SA-086（#4a、#4b）。三支腳本在 rc.8 回歸後改寫（2556cf894），所以不是同一套檢查的退步；失敗項都在 PM 對 v0.8.0-rc.18 已判 FAIL 的範圍內。
- SA-087、SA-088、SA-255、SA-240、SA-210 在 rc.8 就是 FAIL 或 TIMEOUT；SA-173 在 rc.8 沒有列出，PM 最新判定為 FAIL，其中 #14a～#14j 屬 D-174。這幾項我沒有逐條追根因。
- D-009、D-027、D-032、D-033、D-034、SA-091、SA-216、SA-238、SA-242、SA-250 由 FAIL 變為 PASS。

**待辦：**
- **PM：** 請裁決是否同意登錄 D-036、D-123、D-160、SA-067、SA-196 為非產品回歸，只限 v0.9.0-rc.9。登錄工具在 #666，合入後由 rel-triage 執行。
- **PM：** D-174（`--safe-mode` 可繞過 managed 限制）屬安全問題，修正只歸 v0.11.0，rc.9 實測仍可繞過。請確認 v0.9.0 正式版是否接受並列為已知限制。
- **qa：** `D-160.sh` 的 #6、#7 請在 v0.9.0 起改記 SKIP，或改用選單操作；`SA-196.sh` 的 G7 餘裕太小，單獨重跑也用了 297 秒，請加長時限或獨立執行。
- **coordinator：** 守門誤還原的處理見 /home/ubuntu/Workspace/oh-my-moda/handoff/HOOK-onfailure-migrate-coordinator.md 。

本單之後不再編輯，以免影響三線的出版間隔保護；裁決請寫在其他單或直接回覆。
