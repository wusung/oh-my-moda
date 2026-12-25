**Task ID:** REGRESS-96faae3ba（驗收回歸：已驗收功能在部署 96faae3ba 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 96faae3ba（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-a72de298b.md 中為 PASS 或未列）：D-079 D-086 D-096 D-122 D-123 D-137 D-179 MAIN-CI-fail-cd682be20296 SA-013 SA-065 SA-092 SA-212 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-96faae3ba.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-96faae3ba-<swe>` 會自動 cherry-pick 到部署 96faae3ba 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 裁決（rel-triage）

**不需修：** 本輪 FAIL 無新產品回歸。不派 rel-swe；不開修正分支；不請 rel-pm 登錄 defect。腳本問題列給 qa；未驗收項目歸 backlog／PM。

### 證據

- 產品程式碼無變動：`git -C /home/ubuntu/Workspace/oh-my-moda diff --stat a72de298b 96faae3ba -- oh-my-moda/crates oh-my-moda/Cargo.toml oh-my-moda/Cargo.lock` 輸出為空。本批與上一份 `regress-a72de298b` 的產品碼相同。
- 報告表列數 251 → 304：多出的任務是首次納入報告，不是部署後新壞。
- 上一份報告無 D-148、D-174、D-177、D-179、D-183、D-184、D-195、D-213、D-226、D-235、D-236、D-245、D-249、D-250、SA-065 列；D-180 由 FAIL 轉 PASS。
- 報告 header 記錄執行檔中途由 g96faae3ba 換為 ge2786c91f；本輪沙盒使用開始時的固定副本。
- 版本閘未修：`oh-my-moda/tests/acceptance/D-086.sh:105`、`D-122.sh:108` 仍對 `0.0.0` 判 `NEW=False`（本 commit 驗收腳本未改）。

### 歸屬分類

| 類別 | 任務 | 結論 |
|---|---|---|
| 腳本（版本閘，已在 a72 裁決） | D-079 D-086 D-096 D-122 D-137 SA-242 | 腳本問題，交 qa（清單見 `REGRESS-d34e3b2a8-triage.md` 與 `REGRESS-a72de298b-triage.md`） |
| 腳本（版號格式／協議／參數，已在 d34e3b2a8 裁決） | D-123 SA-092 SA-212 SA-013 | 腳本問題，交 qa |
| 腳本（依 tag 查 CI） | MAIN-CI-fail-cd682be20296 | 腳本問題（報告：找不到 tag `v0.0.0-main.g96faae3ba`），交 qa |
| 腳本（既有判定，a72 已列） | D-020 D-023 D-044 D-057 D-081-ext D-084 D-089-moda-ui D-094 D-095 D-095-supp D-105 D-106 D-114 D-159 D-164 SA-063 SA-067 SA-083 SA-087 SA-118 SA-119 SA-134 SA-172 SA-173 SA-184 SA-200 SA-201 SA-203 SA-210 SA-213 SA-220 SA-255 SA-271 SA-314 | 與 a72 同列，本輪不重判；沿用既有 Reply 與 PM 裁決（D-114、D-227 為 PM 判定產品缺陷，backlog Redo，不在 triage 範圍） |
| 未驗收（qa 已記 FAIL，報告標「尚未驗收通過，不擋正式版」） | D-148 D-174 D-177 D-179 D-183 D-184 D-195 D-213 D-226 D-235 D-236 D-245 | 非回歸。各 `驗收實測 <ID>: FAIL（qa）` commit 早於本部署。歸 backlog／PM |
| 報告已標 Redo | D-194 D-218 D-227 | 驗收檔已判 ACCEPTANCE FAIL，只標 Redo，不擋正式版。不在本單範圍 |
| 偶發／環境 | SA-065 | 本輪 FAIL 但報告無對應 FAIL 行。重跑（沙盒 `/home/ubuntu/Workspace/ommd-sandbox/rel-triage/sa065-96faae3ba`，執行檔 e2786c91f）：全部 PASS，0 FAIL。判偶發，交 qa 確認是否重驗 |
| 偶發／環境 | D-249 D-250 | qa 於 02:04／02:06 記 PASS；本輪報告各 `FAIL` 行的「結果：」為空。重跑兩支（沙盒 `…/rel-triage/<ID>-rerun2`）：D-249 PASS=10 FAIL=0 SKIP=4；D-250 PASS=7 FAIL=0 SKIP=1。判環境，交 qa 重驗 |
| 已修 | D-180 | 由 FAIL 轉 PASS（47 PASS／0 FAIL）。PR #806 相關項目，不需處理 |

### 需 PM／lead 處理（非 triage）

- D-148：fs 工具已於 D-182（a3c578ff8）移除，REQ-298 AC 文字仍要求 fs，規格與實作不一致。交 PM 裁決（需求面）。
- D-174：AC-051-13 safe 模式工具清單 16 項、一般 17 項，差 `Skill`。屬需求行為是否預期，交 PM 裁決。
- D-179：來源「外掛」的 MCP 伺服器不啟動（14ctl-srcg、14a-srcg）。qa 已記 FAIL，歸 D-179 backlog 排程（lead）。

### 阻擋

- 無。qa 分頁仍無法接單（`wD:p3AS` blocked on D-124）。腳本修正清單需 qa 接手時再派。
