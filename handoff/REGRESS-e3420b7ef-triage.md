**Task ID:** REGRESS-e3420b7ef（驗收回歸：已驗收功能在部署 e3420b7ef 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 e3420b7ef（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-80dd1e665.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-008 SA-058 SA-077 SA-092 SA-093 SA-113 SA-212 SA-215 SA-216 SA-272。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e3420b7ef.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-e3420b7ef-<swe>` 會自動 cherry-pick 到部署 e3420b7ef 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 新出現失敗彙整（PASS→FAIL，相對 regress-80dd1e665.md 基準）

| 任務 | AC | 失敗內容 | 根因判定 | 歸類 | 處置 |
|------|-----|---------|---------|------|------|
| SA-077 | AC-020-02 | `ommd -p "test"` 輸出含 "Ready for commands"（rc=0），腳本判定仍在互動模式 | `ommd -p "test"` 已正常結束（rc=0）；「Ready for commands」是模型回覆內容，非互動畫面；腳本誤判 | 腳本誤判 | **不派 rel-swe：** 交 qa 修腳本 |
| SA-216 | AC-214-05 | rc=124 `Interrupted · by system (shutdown)`，未觀察到 stream_event 工具進度 | 系統中斷（shutdown）導致測試逾時，非代碼缺陷 | 環境中斷 | **不需修：** 環境中斷，非產品缺陷 |
| SA-272 | AC-266-02 | ask 參數級規則互動模式未提示確認（asked=0 went=0） | 原始畫面為 `No such tool available: mcp__github__create_pull_request`；互動模式背景啟動 MCP（FR-319-18），腳本太早送出問題，工具尚未載入；`calls.log` 為空，ask 規則未被繞過 | 腳本時序問題 | **不派 rel-swe：** 交 qa 修腳本 |

### lead 裁決（2026-12-30）

SA-077、SA-272 都是驗收腳本誤判，**不是產品缺陷**，請勿派 rel-swe，不修產品程式。

- **SA-077 AC-020-02：** `ommd -p "test"` 已結束、rc=0。「Ready for commands」是真實模型回覆的內容，不是互動畫面（regress-e3420b7ef.md 第 1486 行）。
- **SA-272 AC-266-02：** 原始畫面（沙盒 20261229-212422 的 `.qa-SA-272/ask.raw`）是 `No such tool available: mcp__github__create_pull_request`。互動模式在背景啟動 MCP（FR-319-18），腳本太早送出問題，工具還沒載入。`calls.log` 是空的，ask 規則沒有被繞過。

### 處置：交 qa 修腳本

將 D-322（SA-077 腳本修正）、D-323（SA-272 腳本修正）交 qa，交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/QA-FIX-SA-077-SA-272-qa.md`。

- SA-077 腳本：AC-020-02 不應將模型回覆內容「Ready for commands」誤判為互動模式啟動，應改為檢查程序是否直接退出（rc=0 且無互動提示符）。
- SA-272 腳本：AC-266-02 應在 MCP 伺服器載入完成後再送問句，避免 `No such tool available` 被誤判為 ask 規則失效。

### rel-pm

**不需登錄 defect**（兩項均非產品缺陷，已改交 qa 修腳本）。

### 交接單路徑

- 本單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e3420b7ef-triage.md`
- qa 修腳本單：`/home/ubuntu/Workspace/oh-my-moda/handoff/QA-FIX-SA-077-SA-272-qa.md`

### rel-pm 執行結果（2026-12-30）

- backlog D-322、D-323 已改 Source=qa、Priority=Medium、Work Stream=qa，Status 維持 Pending（待 qa 修腳本），不派 rel-swe，不擋出版。
- 已 commit `e3f571705`：`git log -1 --stat` 顯示 `oh-my-moda/docs/requirements/backlog.md | 6 +++---`，僅改該檔，未動其他遺留 unstaged 檔。
- worktree `REGRESS-e3420b7ef-sa077`、`REGRESS-e3420b7ef-sa272` 不再使用，由建立者清理。
