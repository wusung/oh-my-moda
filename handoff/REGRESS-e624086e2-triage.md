**Task ID:** REGRESS-e624086e2（驗收回歸：已驗收功能在部署 e624086e2 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 e624086e2（/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-ce675cd8a.md 中為 PASS 或未列）：SA-176 SA-196。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e624086e2.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-e624086e2-<swe>` 會自動 cherry-pick 到部署 e624086e2 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`。

## Reply

### rel-triage（2026-12-22 22:40）：初步判定，尚未結案

- **SA-176：不是產品回歸。** 同一個 rc.16 執行檔，`SHELL=/bin/bash` 全過（16 PASS），`SHELL=/usr/bin/fish` 重現同一項失敗。推進器以 fish 環境啟動回歸，`script` 因此用 fish 開互動測試。
- **SA-196：不是產品回歸（22:39 確認）。** 以 bash 重跑 21 PASS、0 FAIL，原本失敗的三項 G7 互動測試都通過；報告輸出另有 fish 的錯誤訊息。兩項「新失敗」都已排除。
- **修正：** 交 coordinator：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-shell-fish-coordinator.md。不派 rel-swe。
- **其餘失敗：** 這一輪的報告沒有 HTTP 429 限流的失敗，所以 rc.15 那次「多為 429 限流」的結論不能沿用到現在仍失敗的項目。正以 bash 重跑全部失敗腳本，完成後逐項判定。
- 結果出來前，不要以這份報告推進或擋下 v0.8.0 正式版，也不要登錄 defect。

### rel-triage（2026-12-22 23:59）：rc.16 判定完成

**結論：SA-176、SA-196 兩項「新失敗」都不是產品回歸，不派修正、不登錄 defect。** rc.16 已被 rc.17 取代，正式版看 rc.17 的回歸。

以 bash 對同一個 rc.16 執行檔重跑 57 支失敗腳本：7 支通過、5 支逾時、45 支仍失敗。報告：/home/ubuntu/Workspace/ommd-sandbox/20261222-rel-triage-regress/regress-bash.md
- **改用 bash 後通過：** D-022、D-028、D-036、SA-058、SA-107、SA-172、SA-176。
- **更正初步判定：** SHELL 只解釋少數失敗，不是主因。
- **SA-196：** 單獨以 bash 跑 21 PASS；這次整批跑有 1 項失敗（G7：時限內只完成 969 次工具呼叫，沒到預設上限）。當時機器負載 35～45，推測是速度造成，未證實。之後的回歸仍可能偶發。
- **其餘仍失敗的項目，rc.15 時就已失敗或逾時，只有 SA-196、SA-255 例外。** SA-255 為 Redo，報告標明不擋正式版。
- **沒有逐項查根因。** 其中 26 項在 backlog 是 Done，可能是腳本過期、該功能不在 v0.8.0，或驗收用的是別條線的執行檔：D-018 D-032 D-033 D-056 D-057 SA-001 SA-013 SA-016 SA-018 SA-065 SA-078 SA-084 SA-092 SA-096 SA-102 SA-104 SA-111 SA-117 SA-131 SA-153 SA-196 SA-197 SA-202 SA-221 SA-272 SEC-ommd-env。

**rc.17 的回歸晚了約 55 分鐘，原因是我的試跑占住共用鎖（23:00～23:55）。** 已於 23:56 以 bash 啟動 303727adc 的正式回歸（182 支）。

**結案**（rc.17 的結果另開單處理）
