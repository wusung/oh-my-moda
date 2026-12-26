**Task ID:** REGRESS-66aa1e4f3（驗收回歸：已驗收功能在部署 66aa1e4f3 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 66aa1e4f3（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-f47912d12.md 中為 PASS 或未列）：D-079 D-086 D-116 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-212 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-66aa1e4f3.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-66aa1e4f3-<swe>` 會自動 cherry-pick 到部署 66aa1e4f3 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 裁決（rel-triage）

**不需修：** 本輪無產品回歸。不派 rel-swe，不開修正分支，不登錄 defect。D-116 失敗來自 D-256（REQ-328 rm 執行期攔截）在 `PATH` 前面加上攔截程式目錄，驗收腳本仍期望 `PATH` 不變，屬腳本過期，交 qa 重寫。

### 證據

- 報告 header 與本檔一致（部署 66aa1e4f3）；重跑時 `ommd --version` 為 `0.0.0-main.g46185a534`。
- 產品變更區間 f47912d12→66aa1e4f3：`oh-my-moda/crates` 36 檔（3127 行新增、22 行刪除）。
- D-116 的 `leak` 檢查為 0：credential 清除仍生效。`oh-my-moda/crates/oh-my-moda-config/src/shell.rs:52`（`add_args`）→ `:59`（`script`）→ `:64`（`clean_env`，內含 `remove_inherited_credentials`）。Bash 工具從 `shell.rs` 的 `command()` 取得指令，沒有改動清除路徑。`bash.rs` 移除的那一行呼叫是重複清除，行為不變。
- 唯一 FAIL 為 `對照變數不符=['PATH']`。D-256 的 `rm_guard::path()` 在 `PATH` 前加入攔截程式目錄（`shell.rs:66-67`）。
- 腳本期望位置：`D-116.sh:21`（`PATH` 常數）、`:39`（MCP env）、`:62`、`:71`（判定期望 `PATH` 原樣）。
- 重跑 D-116：`PASS=8 FAIL=1`，唯一 FAIL 同上（`/home/ubuntu/Workspace/ommd-sandbox/rel-triage/D-116-66`）。
- 同一 commit 已在 `oh-my-moda/crates/oh-my-moda-cli/tests/d116_subprocess_env.rs` 把 `PATH` 期望改為 `GUARDED_PATH`（swe 的 D-256 變更）。驗收腳本尚未同步。

### 歸屬分類

| 類別 | 任務 | 結論 |
|---|---|---|
| 腳本過期（D-256 PATH 前綴，REQ-328） | D-116 | 交 qa：`D-116.sh` 判定 `PATH` 須允許攔截程式前綴 |
| 偶發（重跑 PASS，報告有 FAIL 行） | D-155 | 報告 FAIL 10：`import 正向對照失敗`（harness 對照組）。重跑 `PASS=16 FAIL=0`（`/home/ubuntu/Workspace/ommd-sandbox/rel-triage/D-155-66`）。交 qa 查對照組的時序 |
| 偶發（重跑 PASS，報告有 FAIL 行） | D-267 | 報告 19.sess.clp／19.sess.hp「新會話未列出」。重跑 `PASS=103 FAIL=0 SKIP=2`（`/home/ubuntu/Workspace/ommd-sandbox/rel-triage/D-267-66`）。交 qa 查會話列舉的等待時間 |
| 腳本（版本閘／格式／協議／依 tag 查 CI，a72 與 d34e3b2a8 已裁決） | D-079 D-086 D-122 D-123 D-137 SA-013 SA-092 SA-212 SA-242 MAIN-CI-fail-cd682be20296 | 同前幾份報告，交 qa |
| 已修 | SA-065 | 本輪 PASS（前幾輪為偶發 FAIL） |

### 阻擋

- 無產品阻擋。qa 分頁 `wD:p3AS` 仍 blocked（D-124）。腳本過期與偶發清單（D-116、D-155 對照組、D-267 等待時間）待 qa 可接單時再派。
