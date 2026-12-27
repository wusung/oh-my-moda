**Task ID:** REGRESS-cef2049df（驗收回歸：已驗收功能在部署 cef2049df 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 cef2049df（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-8b1a4b5b9.md 中為 PASS 或未列）：D-071 D-079 D-086 D-100 D-116 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-065 SA-092 SA-212 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-cef2049df.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-cef2049df-<swe>` 會自動 cherry-pick 到部署 cef2049df 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 裁決（rel-triage）

**不需修（產品）。不派 rel-swe。**

**判定依據：** 移交單列出的 14 個任務（D-071、D-079、D-086、D-100、D-116、D-122、D-123、D-137、MAIN-CI-fail-cd682be20296、SA-013、SA-065、SA-092、SA-212、SA-242）在上一份報告 `regress-8b1a4b5b9.md` 中已全為 FAIL。與本報告 `regress-cef2049df.md` 的 PASS/FAIL 狀態逐一比對，完全相同，未惡化，不屬新回歸。移交單所稱「新出現失敗」不成立。

AGENTS.md：46 行；main HEAD：005b95c8a。

| 任務 | 前一報告 (8b1a4b5b9) | 本報告 (cef2049df) | 歸屬 |
|---|---|---|---|
| D-071 | FAIL 10/1 | FAIL 10/1 | rel-swe-20262471 已派（根因懷疑 `082b940c5` protect()+registry；PR #851 僅含 SA-088 目錄清理，D-071/D-100/SA-082 仍開） |
| D-079 | FAIL 17/3 | FAIL 17/3 | MCP 工具不可用（`No such tool available: mcp`），環境/端點問題，非產品缺陷 |
| D-086 | FAIL 14/2 | FAIL 14/2 | MCP `enabledMcpjsonServers` 未載入，同上 `mcp` 工具不可用 |
| D-100 | FAIL 18/4 | FAIL 18/4 | managed provider 連線錯誤，rel-swe-20262471 已派 |
| D-116 | FAIL 8/1 | FAIL 8/1 | PATH 變數殘留（D-256 `rm_guard::path` 前綴），腳本過期，交 qa |
| D-122 | FAIL 0/12 | FAIL 0/12 | 版本閘把 `0.0.0-main` 判為舊版，腳本層問題，交 qa |
| D-123 | FAIL 27/3 | FAIL 27/3 | `0.0.0-main.gcef2049df` 非合法 SemVer，腳本層問題，交 qa |
| D-137 | FAIL 41/5 | FAIL 41/5 | MCP 載入失敗（`No such tool available: mcp`），同上 |
| MAIN-CI-fail-cd682be20296 | FAIL 0/1 | FAIL 0/1 | 無對應 tag `v0.0.0-main.gcef2049df`，版本/tag 問題，交 qa |
| SA-013 | FAIL 5/1 | FAIL 5/1 | `--tools default` 傳空工具清單（bash 缺失），參數順序問題，交 qa |
| SA-065 | FAIL 3/1 | FAIL 2/2 | 計數微調（PASS 3→2，FAIL 1→2），仍為既有 FAIL，非新失敗 |
| SA-092 | FAIL 27/3 | FAIL 27/3 | 與 D-123 相同版本解析錯誤，腳本層問題，交 qa |
| SA-212 | FAIL 4/2 | FAIL 4/2 | 遠端控制往返失敗 (rc=124)，已知問題 |
| SA-242 | FAIL 8/1 | FAIL 8/1 | `read` 工具內容不正確，已知問題 |

**已修復（供參考）：** D-226、D-245、D-267 從 FAIL 變 PASS（D-267 此前曾被誤判為新失敗，現已恢復 PASS 106/0）。

### 補充（用戶提供的重跑資料，部署版 8d99cf529）

- **SA-065 仍 FAIL，非偶發**：腳本 R3 規則把 doctor 輸出新行 `Bash tool shell: /bin/bash (bash 5.3.9(1)-release)` 版本字串內的 `9(1)` 判為「括號前缺空白」，錯判為違規；根因來自 D-225（#736），屬腳本規則問題，非產品缺陷，交 qa 修腳本。
- **D-116、D-071、D-100、SA-082、SA-013、SA-212**：部署版 8d99cf529 重跑仍 FAIL，與前幾輪失敗項相同，屬既有問題，無新惡化。
- **14 項全部確認**：在前一份報告 `regress-8b1a4b5b9.md` 中皆已為 FAIL，本輪無新回歸。

更新 SA-065 歸屬：腳本 R3 規則誤判（D-225/#736），非產品缺陷，交 qa 修腳本。

**預計驗證方式：** 下一輪 regress 報告若上述 14 任務狀態不變，視為無新回歸；不需派 rel-swe，也不需 rel-pm 登錄新 defect。

交接單絕對路徑：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-cef2049df-triage.md`
