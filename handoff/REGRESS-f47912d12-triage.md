**Task ID:** REGRESS-f47912d12（驗收回歸：已驗收功能在部署 f47912d12 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 f47912d12（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-e2786c91f.md 中為 PASS 或未列）：D-079 D-086 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-065 SA-092 SA-212 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-f47912d12.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-f47912d12-<swe>` 會自動 cherry-pick 到部署 f47912d12 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 裁決（rel-triage）

**不需修：** 本輪無新產品回歸。不派 rel-swe，不開修正分支，不登錄 defect。新增失敗 D-196、D-217 的根因是 SA-355（核准詢問改為選單，REQ-316 B1，commit `27df429eb`，PM 2026-12-23 採用）；兩支驗收腳本仍偵測舊文字詢問 `Allow this action?`，屬腳本過期，交 qa 重寫。

### 證據

- 報告 header：執行檔由 f47912d12 換為 66aa1e4f3，本輪使用開始時固定副本。
- 與 e2786c91f 報告比對（FAIL 集合）：
  - 新增 FAIL／TIMEOUT：D-196、D-217。
  - 轉為 PASS：D-125、D-144、D-149、D-160、D-163、D-180、D-181、D-195、D-219、SA-137、SA-153、SA-180。
  - 與 `REGRESS-e2786c91f-triage.md` 中的 rel-swe 結論一致：e2786c91f 的互動失敗在後續 commit 中已不再重現。
- 產品變更區間 e2786c91f→f47912d12：`oh-my-moda/crates` 61 檔，含 SA-355（`27df429eb`）、D-199（`1627e5940`、`207806c77`、`888f554ff`）、D-297（`24230fa31`，PR #840）。

### 歸屬分類

| 類別 | 任務 | 結論 |
|---|---|---|
| 腳本過期（SA-355 選單） | D-196 | FAIL 07：腳本以 `y` 答覆舊文字詢問（`D-196.sh:253`、`:307`）。REQ-316 K3 明定選單中 `y` 沒有作用，產品行為符合規格。交 qa |
| 腳本過期（SA-355 選單） | D-217 | 重跑 FAIL L4（50 次 race 中詢問出現=False）。`D-217.sh:185`、`:256` 等待 `Allow this action\?`，選單不顯示此文字。原報告的 TIMEOUT 為 harness 逾時。交 qa |
| 腳本（既定行為，已在 e2786c91f 裁決） | SA-133、SA-197 | 選 No／Esc 中斷回合為 REQ-316 FR-316-23 既定行為。FAIL 仍在，交 qa 與 PM（需求面）確認腳本期望 |
| 腳本（版本閘／格式／協議／依 tag 查 CI，a72 與 d34e3b2a8 已裁決） | D-079 D-086 D-122 D-123 D-137 SA-013 SA-092 SA-212 SA-242 MAIN-CI-fail-cd682be20296 | 同前幾份報告，交 qa |
| 偶發（報告無 FAIL 行） | SA-065 | 重跑 PASS=4 FAIL=0（`/home/ubuntu/Workspace/ommd-sandbox/rel-triage/sa065-f479`）。與 96faae3ba、e2786c91f 的情形相同：報告的 FAIL 沒有對應行。交 qa 查 harness 的回傳碼處理 |
| 既有 Redo／未驗收 | D-198、D-148、D-174、D-177、D-179、D-183、D-184、D-194、D-213、D-218、D-226、D-227、D-235、D-236、D-245、D-249、D-250、SA-253 等 | FAIL 集合與 e2786c91f 相同或報告已標 Redo／未驗收。不在本單範圍 |

### 阻擋

- 無產品阻擋。qa 分頁 `wD:p3AS` 仍 blocked（D-124）。腳本過期清單（D-196、D-217、SA-133、SA-197、SA-065 harness）待 qa 可接單時再派。
