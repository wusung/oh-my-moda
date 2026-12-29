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
| SA-077 | AC-020-02 | 未給 `--interactive` 時 `ommd -p "test"` 仍進入互動模式（輸出含 "Ready for commands"，rc=0） | `--interactive` 旗標未被尊重，CLI 預設進入互動模式；疑似 SA-355（e3420b7ef）對 `stdin_gate`/`terminal_prompt` 的改動導致 | 產品缺陷 | 派 rel-swe-e3420b7ef-sa077 從 main 修 |
| SA-216 | AC-214-05 | rc=124 `Interrupted · by system (shutdown)`，未觀察到 stream_event 工具進度 | 系統中斷（shutdown）導致測試逾時，非代碼缺陷；MCP 伺服器亦未載入（非互動模式未詢問） | 環境中斷 | **不需修：** 環境中斷，非產品缺陷 |
| SA-272 | AC-266-02 | ask 參數級規則互動模式未提示確認，工具在詢問前已被呼叫（asked=0 went=0 回答前已呼叫=[]） | ask 規則未在工具調用前觸發確認提示；疑似 SA-355（e3420b7ef）對 `approval_prompt/dialog.rs` 的改動導致 | 產品缺陷 | 派 rel-swe-e3420b7ef-sa272 從 main 修 |

### 派工指示（由 推進器 執行）

1. **SA-077 → rel-swe-e3420b7ef-sa077**：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh SA-077 --rel`，修正分支命名 `REGRESS-e3420b7ef-sa077`，從 main 開 worktree，修復 `--interactive` 旗標語義（未給 `--interactive` 時不得進入互動模式）。驗證：`cd <新沙盒> && bash oh-my-moda/tests/acceptance/SA-077.sh <沙盒> ommd`，AC-020-02 須 PASS。

2. **SA-272 → rel-swe-e3420b7ef-sa272**：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh SA-272 --rel`，修正分支命名 `REGRESS-e3420b7ef-sa272`，從 main 開 worktree，修復 ask 參數級規則在互動模式下於工具調用前必須提示確認。驗證：`cd <新沙盒> && bash oh-my-moda/tests/acceptance/SA-272.sh <沙盒> ommd`，AC-266-02 須 PASS。

3. **SA-216**：**不需修**。`Interrupted · by system (shutdown)` rc=124 為環境中斷，非代碼缺陷。不派 rel-swe，不登錄 defect。

### rel-pm 缺陷登錄

請 rel-pm 針對 SA-077 與 SA-272 登錄 defect（同步登錄，不等 PM）：
- Source=defect，優先度最高（擋部署）
- 依據：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e3420b7ef-triage.md`
- SA-077：`--interactive` 旗標未被尊重，未給 `--interactive` 時 CLI 仍進入互動模式（AC-020-02）
- SA-272：ask 參數級規則互動模式未在工具調用前提示確認（AC-266-02）

### 交接單路徑

- 本單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-e3420b7ef-triage.md`
- SA-077 swe 交接單：由 `swe-fix-start.sh SA-077 --rel` 自動建立於 `handoff/`
- SA-272 swe 交接單：由 `swe-fix-start.sh SA-272 --rel` 自動建立於 `handoff/`

### lead 裁決：SA-077、SA-272 都是腳本誤判，不派 rel-swe（2026-12-30）

- **SA-077 AC-020-02：** `ommd -p "test"` 已結束、rc=0。「Ready for commands」是真實模型回覆的內容，不是互動畫面（regress-e3420b7ef.md 第 1486 行）。
- **SA-272 AC-266-02：** 原始畫面（沙盒 20261229-212422 的 `.qa-SA-272/ask.raw`）是 `No such tool available: mcp__github__create_pull_request`。互動模式在背景啟動 MCP（FR-319-18），腳本太早送出問題，工具還沒載入。`calls.log` 是空的，ask 規則沒有被繞過。
- **處置：** 不改產品程式。D-322、D-323 改為腳本問題並交 qa：`/home/ubuntu/Workspace/oh-my-moda/handoff/QA-FIX-SA-077-SA-272-qa.md`。worktree `REGRESS-e3420b7ef-sa077`、`REGRESS-e3420b7ef-sa272` 不再使用，由建立者清理。
