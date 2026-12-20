**Task ID:** REGRESS-9849181ee（驗收回歸：已驗收功能在部署 9849181ee 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 9849181ee（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-00525cb26.md 中為 PASS 或未列）：BOOT-3。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-9849181ee.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-9849181ee-<swe>` 會自動 cherry-pick 到部署 9849181ee 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**triage（2026-12-20）裁決：非回歸，模型行為不穩定＋腳本判定過嚴，不派 swe、不登錄 defect。**
- 報告：`FAIL §3-1 無法判定：模型未呼叫 Bash 執行 git stash`——模型在 auto 模式下沒有呼叫工具，改回問「確認是否執行 `git stash`？（y/n）」，transcript 無工具呼叫，git-guard 沒機會觸發。與 ommd 的 guard 邏輯無關，同腳本（3f8f6215d）在 00525cb26 為 PASS。
- 重跑（部署 /home/ubuntu/.cargo/bin/ommd＝9849181ee，新沙盒 triage-boot3-*，`moda_env.py bash tests/acceptance/BOOT-3.sh` 連跑 2 次）：兩次皆 `PASS §3-1 git stash 送出後被 git-guard 擋下（tool_result 含「禁止 git stash」），tracked.txt 仍為 M、stash 清單為空`（拒絕次數=1）。
- 歸屬：模型端不確定性（同 REGRESS-ad6ab4dfb 的 BOOT-3 情形）。qa（下次驗收時改）：模型未呼叫工具時判 SKIP「無法判定」或自動重試 1～2 次，而非 FAIL；prompt 可加「不要詢問確認，直接用 Bash 執行」。

**不需修：** 9849181ee 無 BOOT-3 回歸；判定方式交 qa。
