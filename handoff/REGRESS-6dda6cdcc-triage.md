**Task ID:** REGRESS-6dda6cdcc（驗收回歸：已驗收功能在部署 6dda6cdcc 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 6dda6cdcc（/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-e624086e2.md 中為 PASS 或未列）：SA-095。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-6dda6cdcc.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-6dda6cdcc-<swe>` 會自動 cherry-pick 到部署 6dda6cdcc 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`。

## Reply

### rel-triage（2026-12-23 02:12）：判定完成

**結論：唯一的新失敗 SA-095 不是產品回歸，不派修正、不登錄 defect。** 失敗的是 1b：真實模型在 Concise 風格下要回 3 句以內，結果取決於模型當次的回應長度。

**依據**
- **送出的內容沒變：** rc.16（通過）與 rc.18（失敗）兩次回歸擷取到的 system prompt，除了日期都相同，含 Concise 的「Answer a single question in 1-3 sentences」。
- **產品碼沒動到：** v0.8.0-rc.16 → rc.18 只改 `classifier.rs`、`commands/update*`、`line_input.rs`，沒有輸出風格相關改動。
- **本來就常失敗：** 在 rc.16 之前，9187d864f、eddb77829、05f4f5c8d、ce675cd8a（rc.15）四份報告的 SA-095 都是 FAIL，只有 rc.16 那次通過。因為比較基準剛好是那一次，才被算成新失敗。
- **重跑：** 02:09 以 rc.18 執行檔、真實模型跑 3 次，Concise 為 6、4、5 句，1b 三次都失敗；其中一次 AC-075-03 也失敗，未查原因。回歸那次為 9 句，rc.16 那次為 3 句。

**限制：** 沒有 rc.16 執行檔可在同一時間對照，所以「模型現在回得比較長」只是推測；「產品沒有改變」則有 system prompt 與 diff 佐證。

**尚待處理**
- **v0.8.0 正式版目前被這一項擋住**（`--promote-check`：WAIT 回歸有新失敗）。1b 依 AC-075-01 的「≤3 句」判定，模型不穩定時會反覆擋住；AC 與腳本要怎麼改由 PM 裁決、qa 執行。
- **流程缺口交 coordinator：** triage 判定「不是產品回歸」後，正式版檢查沒有辦法採計：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-verdict-gate-coordinator.md
- 其餘 52 項不是新失敗，本單沒有逐項查根因；先前的清單見 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/REGRESS-e624086e2-triage.md 。
