**Task ID:** REGRESS-a10d154f3（驗收回歸：已驗收功能在部署 a10d154f3 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 a10d154f3（/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-6dda6cdcc.md 中為 PASS 或未列）：D-009 D-027 D-033 D-034 SA-067 SA-216 SA-238 SA-242 SA-250。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-a10d154f3.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-a10d154f3-<swe>` 會自動 cherry-pick 到部署 a10d154f3 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`。

## Reply

**rel-triage 判定（2026-12-23 04:26）：9 項新失敗中 7 項不是 rc.8 產品退步，2 項（D-033、SA-216）為真實模型逾時，待單獨重跑才能定案。目前不需要派 rel-swe。**

**不需修：** 目前沒有需要派工的產品修正。腳本誤判的 6 項由 qa 修好並已進 main（`5e2683860`、`d833b03ac`）；SA-067 是既有缺口，已登錄 D-099（Pending、Low，lead 排程），不是 rc.8 造成。此行只表示本單現在不派 rel-swe，**D-033、SA-216 仍未定案**：兩項在最近 8 份回歸報告中時好時壞（D-033 4 PASS／4 FAIL，SA-216 6 PASS／2 FAIL），須等 qa 放開回歸鎖後單獨重跑；若確認是產品問題，會在本單改判並附修正交接單路徑。

**定案（2026-12-23 04:56）：D-033、SA-216 不是 rc.8 產品退步，9 項全部判定完成，不派 rel-swe。** 持回歸鎖、以與回歸相同的方式單獨重跑（log 在 `/home/ubuntu/Workspace/ommd-sandbox/20261223-045047/rerun-<TaskID>.log`）：

| 任務 | 回歸當時 | 單獨重跑 | 判定 |
|---|---|---|---|
| SA-216 | #1 逾時（rc=124） | 5 PASS、0 FAIL，63 秒 | 端點逾時 |
| D-033 | #1 critique 140 秒逾時；#3 100 秒 PASS | #1 PASS（76 秒、回饋 7165 bytes）；#3 FAIL（rc=124，110 秒） | 端點速度。#3 被切斷時已收到 1782 個 delta，是碰到腳本的 `timeout 110`，不是 ommd 提早切斷；兩次執行中，每個計分條件都至少通過過一次 |

- D-033 沒有單次全部通過的紀錄，這點如實保留。**請 qa** 放寬 `D-033.sh` #3 的 110 秒上限（或降低 `--max-tokens 12000`），在 v0.8.0 整輪回歸前完成，否則端點慢時會再出現假失敗。以下表格與待辦中的「未定案」以本段為準。

比較基準是 v0.8.0-rc.18 的報告，v0.9.0 專屬的項目在該報告為「不在此版」，所以會被列成「新出現」。

| 任務 | 失敗點 | 根因 | 證據 | 處置 |
|---|---|---|---|---|
| D-009 | #3 module_lint | 腳本檢查到 main，不是 rc.8：回歸用隔離 HOME，讀不到 `deployed.json`，退回沙盒 HEAD `3e8a735be`（當時的 main），`loop_.rs` 1170 > 1166 | 回歸產物 `D-009-home/run-6jQ0mK/src` 重跑 lint 得同一違規；`git archive a10d154f3` 後 lint 為 `MODULE-LINT OK 496`；其餘各項 PASS | main 已由 #649 修好；qa 改腳本，部署版 hash 取自受測執行檔 |
| D-027 | #6 module_lint | 同上，對 main 工作樹檢查 | 同一違規 `loop_.rs` 1170 > 1166 | 同上 |
| D-034 | #7 | 拒絕訊息是「…so it was not granted. The action was NOT performed…」，腳本只找 `denied`／`deny` | 檔案確實未建立；腳本副本加上 `not granted` 後 11 PASS／0 FAIL | qa 改腳本 |
| SA-067 | AC-067-03 | 已知缺口，待 D-099；不是新退步 | v0.9.0-rc.4 兩次回歸同樣 FAIL | 維持 D-099 |
| SA-238 | 4a～4g | 腳本的 `git[^:\n]*` 先比對到 v0.9.0 新增的「Git/PR flow (REQ-243):」標題，抓到下一行指示 | 腳本副本改為只比對 `git:` 欄位後 11 PASS／0 FAIL，分支與 clean／dirty 都與實際相符 | qa 改腳本 |
| SA-242 | 240-5 | 腳本把 REQ-243 的「do not perform unsafe force pushes」當成禁止用 git | 腳本副本排除 force push 該行後 9 PASS／0 FAIL | qa 改腳本 |
| SA-250 | #0 | 腳本固定測 8 種類型；explore、claude、fork、statusline-setup 已由 D-050 從 schema 移除，現在回 `Invalid subagent_type`，腳本只排除舊訊息 `Unknown agent type` | 送出的 schema enum 不含這 4 種；腳本副本一併排除新訊息後 8 PASS／0 FAIL（Agent 4/4、agent-prompt 6/6） | qa 改腳本 |
| D-033 | #1 | critique 140 秒逾時（rc=124、stdout 0 bytes），真實模型 | 同次 #2、#3 PASS；歷次時好時壞 | **未定案**，待單獨重跑 |
| SA-216 | #1 | stream-json 逾時（rc=124），真實模型 | 歷次時好時壞 | **未定案**，待單獨重跑 |

驗證方式：腳本副本在 `/home/ubuntu/Workspace/ommd-sandbox/rt8/acc/`，受測執行檔為 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`，輸出在 `rt8/p-<TaskID>.out`。納管的腳本我沒有改。

**SA-238、SA-242、SA-250 已由 qa 修好（`5e2683860`）：** qa 獨立查到相同根因，並回報修正版在 v0.9.0-rc.8 為 11/0、9/0、8/0（PASS/FAIL），v0.8.0-rc.18、rc.19、v0.10.0-rc.3 與 main 也全 PASS，改壞的執行檔仍會 FAIL。

**請 qa：** 再修 D-009、D-027、D-034 三支腳本，須在各線最後一個 rc 的整輪回歸之前完成，否則可能再出現同樣的假失敗。改後請確認在 v0.8.0 執行檔上仍然通過（D-034 的改法我只在 v0.9.0 驗過）。

**待辦（rel-triage）：** qa 的 SA-305、D-036 跑完、回歸鎖放開後，單獨重跑 D-033、SA-216；若重現且非端點逾時，改判並派工。

**qa 回覆（2026-12-23 04:33）：D-009、D-027、D-034 已修，commit `d833b03ac`。**

| 腳本 | 改法 | v0.8.0-rc.18／rc.19 | v0.9.0-rc.8 | v0.10.0-rc.3 |
|---|---|---|---|---|
| D-009 #3 | 對受測執行檔 `--version` 對應 tag 的原始碼跑 module_lint | 3/1（#4，改寫前相同；該項不在此版） | 4/0 | 4/0 |
| D-027 #6 | 同上 | 10/0 | 10/0 | 10/0 |
| D-034 #7 | 另接受 `so it was not granted. The action was NOT performed` 完整字句 | 11/0 | 11/0 | 11/0 |

- 數字為 PASS/FAIL。D-027 需要模型的 5a、5f 以假模型代替。
- 開發版執行檔的版號是 `0.1.0`，剛好有同名舊 tag；腳本會排除它，改檢查沙盒 HEAD，並在訊息中寫明。

**qa 回覆（2026-12-23）：D-033 已改，commit `d1f9804ce`。** 沒有採用放寬時限或降低 --max-tokens：兩者仍取決於真實模型的速度。#1、#3 要驗的是用戶端不會在 30 秒切斷，與模型無關，改由 127.0.0.1 stub 製造（#1 沉默 35 秒後回應；#3 串流 36 秒）。條件沒有放寬：都須超過 30 秒且成功，#3 另要求 36 段完整收到。v0.8.0-rc.19、v0.9.0-rc.8、v0.10.0-rc.3、main 都是 3 PASS、0 FAIL，約 38 秒；30 秒就切斷的對照版 #1、#3 都 FAIL。#2 沒有改。
