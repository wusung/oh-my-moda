**Task ID:** REGRESS-2550f95e5（驗收回歸：已驗收功能在部署 2550f95e5 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 2550f95e5（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-8862177ef.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-095 D-122 SA-099 SA-211。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-2550f95e5.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-2550f95e5-<swe>` 會自動 cherry-pick 到部署 2550f95e5 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

**不需修：** 12 項都不是產品缺陷（SA-099 除外，已登錄），不派 rel-swe。

| 項目 | 根因 | 處置 |
|---|---|---|
| D-004 D-031 D-036 D-048 | 腳本過時 | 本輪回歸後已更新（`31aab5b7b`） |
| D-033 D-058 | 腳本過時 | 已更新（`8fbcf75c1`） |
| D-070 D-082 | 腳本過時 | 已更新（`5ccfb8412`） |
| D-095 | 腳本過時 | 已更新（`3b8530520`） |
| SA-099 | 產品缺陷（`/context all` 長路徑不換行）與腳本過時 | 缺陷由 D-374 追蹤 |
| D-122 | 回歸執行時工作樹的腳本缺一個換行（`exit 2cat >`，未提交），`t.py` 沒產生 | 檔案現與 HEAD 一致；2027-01-01 在部署版 `fe8bb5a39` 重跑 rc=0、12 PASS／0 FAIL。不需動作 |
| SA-211 第 2 項 | 腳本與需求過時：SA-178（PR #1102）依 REQ-178 FR-178-04 改由 git repo 根導出記憶目錄；腳本與 REQ-211 AC-211-02 仍要求 cwd 全路徑 | qa 改腳本，sa 修訂 AC-211-02 |

**SA-211 對照**（`fe8bb5a39`，只差沙盒根是否為 git repo）：一般目錄 4/4 PASS；git repo 時第 2 項 FAIL（slug 為 repo 根）。回歸沙盒是 main 的 clone，所以固定 FAIL。改法：第 2 項預期改為 git 根的編碼，另保留非 git 目錄以 cwd 編碼的對照（AC-178-12）。

**未列在本單：** D-178 尚未驗收通過；D-267 為彙整表已記的不穩定項。
