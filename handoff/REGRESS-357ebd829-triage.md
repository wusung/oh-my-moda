**Task ID:** REGRESS-357ebd829（驗收回歸：已驗收功能在部署 357ebd829 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 357ebd829（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-7f3313a3f.md 中為 PASS 或未列）：D-071 D-079 D-086 D-100 D-116 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-008 SA-013 SA-088 SA-092 SA-212 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-357ebd829.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-357ebd829-<swe>` 會自動 cherry-pick 到部署 357ebd829 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 裁決（rel-triage）

**不需修：** 本輪無新產品回歸。不派 rel-swe，不開修正分支，不登錄 defect。新增 FAIL 的 SA-008 是驗收執行方式問題（腳本要求經 `scripts/py/moda_env.py` 執行，本次 regress 未經此包裝），交 qa 確認執行方式。

### 證據

- 產品程式碼變動 7f3313a3f→357ebd829：`oh-my-moda/crates` 42 檔（+2533／-120），含 D-293（agent 深度限制）、D-220（bash 規則與 find 移除）、permission／protected 等。本次新增 FAIL 只有 SA-008，與這些變動無直接對應。
- 與 7f3313a3f 比對：
  - 新增 FAIL：SA-008。
  - 轉為 PASS：BOOT-3、D-194、D-267。
- SA-008 重跑：
  - 直接執行（與 regress 相同）的報告 FAIL 1：`未出現全部五層 marker：MODA-ENV WARN 讀不到 moda 金鑰檔`。
  - 依腳本標頭要求經 `scripts/py/moda_env.py` 執行：`PASS=7 FAIL=0 SKIP=0`（沙盒 `/home/ubuntu/Workspace/ommd-sandbox/rel-triage/SA-008-357`）。
  - 腳本標頭（第 3 行）明定「須經 moda_env.py 執行（注入模型端點金鑰）」。未讀取任何金鑰檔。
- 承接項目（與前單相同，本單不結案）：
  - D-071、D-100、SA-082、SA-088 仍 FAIL。
  - `rel-swe-20262471` 回報：D-071、D-100、SA-082 的根因推定為 `082b940c5`（`protect()` 與登記機制）；SA-088 修正為 PR #851（`34e9ae678`，合入 main `ac1edac92`）。PR #851 不在 357ebd829 內，因此 SA-088 仍 FAIL 是預期結果。
  - 上述四項的後續處理在 `REGRESS-46185a534-triage.md`。

### 歸屬分類

| 類別 | 任務 | 結論 |
|---|---|---|
| 腳本執行方式（非產品） | SA-008 | 交 qa：regress 執行須經 `scripts/py/moda_env.py`，或腳本改為自行判斷金鑰缺失並報告。經包裝執行時 PASS |
| 承接（D-187 系列） | D-071、D-100、SA-082、SA-088 | 見 `REGRESS-46185a534-triage.md`；SA-088 修正已在 main（PR #851） |
| 偶發（前單已記） | SA-065、D-267 | 本輪 D-267 PASS；SA-065 本輪 FAIL 不在差集，維持前裁決 |
| 腳本（D-256 PATH 前綴） | D-116 | 交 qa（見 `REGRESS-66aa1e4f3-triage.md`） |
| 腳本（版本閘／格式／協議／依 tag 查 CI，前幾份已裁決） | D-079 D-086 D-122 D-123 D-137 SA-013 SA-092 SA-212 SA-242 MAIN-CI-fail-cd682be20296 | 交 qa |

### 阻擋

- 無產品阻擋。qa 分頁 `wD:p3AS` 仍 blocked（D-124），腳本過期清單待 qa 可接單時再派。
