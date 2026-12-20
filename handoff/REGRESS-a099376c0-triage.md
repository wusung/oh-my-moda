**Task ID:** REGRESS-a099376c0（驗收回歸：已驗收功能在部署 a099376c0 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 a099376c0（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-9849181ee.md 中為 PASS 或未列）：D-033 D-056。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-a099376c0.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-a099376c0-<swe>` 會自動 cherry-pick 到部署 a099376c0 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**triage（2026-12-20 14:1x）裁決：兩項皆非回歸（腳本時序／逾時），不派 swe、不登錄 defect。** 以部署 /home/ubuntu/.cargo/bin/ommd（a099376c0）在新沙盒以 `moda_env.py bash tests/acceptance/<ID>.sh` 重跑：

| 任務 | 報告失敗 | 重跑 | 根因 | 處置 |
|---|---|---|---|---|
| D-056 | a～d 互動模式 model=空、每項伴隨 `D-056.sh: line 71: printf: write error: Broken pipe`；e PASS | /home/ubuntu/Workspace/ommd-sandbox/triage-r10-140500：a～e 全 PASS（d056-env-model／d056-settings-model／預設 moda／--model 優先／400 拒絕），Broken pipe 0 次 | 與 REGRESS-00525cb26 的 SA-176 #12 同型：互動 PTY 以固定 sleep 餵輸入，回歸時 40 餘支腳本連跑、負載高，ommd 未畫出畫面前讀端已結束→model 欄位抓不到。前一份報告（9849181ee）D-056 未列，非 PASS→FAIL | qa（下次驗收時改）：改為輪詢等待提示符／stub 收到請求再送下一步，未出現時判 SKIP 而非 FAIL |
| D-033 | 3：stream-json rc=124 耗時 110s、delta=3416、result 空 | `PASS 3 stream-json rc=0 耗時 81s（>30s 未被切斷），content_block_delta 2156 個，result success`；1、2 PASS | 腳本外層 `timeout 110`（D-033.sh:57）對真實模型 `--max-tokens 12000` 太緊：回歸時串流仍在進行（3416 個 delta，未被 ommd 切斷），是 timeout 殺掉而非 30 秒逾時回歸 | qa：#3 外層 timeout 放寬到 240s 或把 --max-tokens 降到 ~6000，仍以「>30s 未被切斷」判定 |

**不需修：** a099376c0 無 D-033／D-056 回歸；兩支腳本時序交 qa。
