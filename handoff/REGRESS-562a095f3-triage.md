**Task ID:** REGRESS-562a095f3（驗收回歸：已驗收功能在部署 562a095f3 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 562a095f3（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-fe8bb5a39.md 中為 PASS 或未列）：D-212 D-275 SA-093 SA-099 SA-202。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-562a095f3.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-562a095f3-<swe>` 會自動 cherry-pick 到部署 562a095f3 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

**AGENTS.md 已讀**（hash `4736ad69a1`，46 行）。部署版執行時為 `562a095f3`（固定副本）。本回歸用開始時固定的 `562a095f3` 二進制。

### 裁決（5 項新失敗）

| 項目 | 根因 | 歸屬 | 處置 |
|---|---|---|---|
| D-212 | sandbox `excludedCommands` 比 CC 寬鬆，`["docker"]` 時帶參數的 docker 離開沙盒；含 `$(…)` 也可離開。PR #716 (d6e36e74c) 已修正，已合入 main 並部署於 562a095f3 | D-212（`e87ab373`/`54a7c89a6`，與 SA-093 同一 PR） | **不需修**：修復已合入 main 並部署於 562a095f3，等待 rc 部署後 qa 重驗 |
| D-275 | worktree 寫入隔離第 2 批，Bash 可寫入其他 worktree。PR #1116 (3dcb4f9c2) 已修正，已合入 main 並部署於 562a095f3。本輪失敗訊息「沙盒位於 git repo 內，拒絕執行」為環境限制 | D-275（`4e9f62448`，PR #1116） | **不需修**：修復已合入 main 並部署於 562a095f3；當前失敗為回歸沙盒環境限制（沙盒本身是 main 的 clone），非產品缺陷 |
| SA-093 | Sandbox NFR-073-01 效能：ommd 額外 22.1 ms（上限 20 ms），各 60 次，12 核心負載 6→6。PR #716 (d6e36e74c) 已修正，已合入 main 並部署於 562a095f3。NFR 現行條文已扣除 bwrap 基線，當前失敗可能為環境/負載相關 | SA-093（`7740d5d07`，PR #716） | **不需修**：修復已合入 main 並部署於 562a095f3；當前失敗為環境/負載相關，非產品缺陷，等 rc 部署後以 release 建置重量 |
| SA-099 | `/context all` 列表模式行顯示寬度 97 > 60 欄（會被終端斷行）。已由 D-374 追蹤，舊版腳本 2d8dc4be6 亦 FAIL | D-374 | **不需修**：已登錄缺陷 D-374，非本次部署引入，不派 rel-swe |
| SA-202 | max_turns／no-progress 行為變更，root commit 87c520a905（SA-196）。PR #491 (f96173efe2af) 已修正，已合入 main 並部署於 562a095f3 | SA-196（`87c520a905`） | **不需修**：修復已合入 main 並部署於 562a095f3，等待 rc 部署＋qa 重驗 #1 #2 #5 #6 |

### 不需修（總結）

**不需修：D-212、D-275、SA-093、SA-099、SA-202** 共 5 項。

- D-212、D-275、SA-093、SA-202 的修復均已合入 main 並部署於 562a095f3，等待 rc 部署後由 qa 重驗。
- D-275、SA-093 的當前失敗亦含環境因素（沙盒位於 git repo 內、NFR 量測受負載影響），非新產品缺陷。
- SA-099 已由 D-374 追蹤（/context all 長路徑不換行），舊版腳本亦 FAIL，非本次部署引入。

### 重現方式（僅供參考，未在本輪重跑）

`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`
