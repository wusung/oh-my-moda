**Task ID:** REGRESS-2398ecd5e（驗收回歸：已驗收功能在部署 2398ecd5e 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 2398ecd5e（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-0c4d9bdc0.md 中為 PASS 或未列）：BOOT-3 D-027 D-031 D-036 D-071 D-079 D-086 D-100 D-101 D-116 D-122 D-123 D-212 MAIN-CI-fail-cd682be20296 SA-008 SA-013 SA-058 SA-077 SA-090 SA-092 SA-095 SA-099 SA-103 SA-113 SA-114 SA-212 SA-216。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-2398ecd5e.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-2398ecd5e-<swe>` 會自動 cherry-pick 到部署 2398ecd5e 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 已重跑確認（非逾時，產品真失敗）

**D-122** → 產品缺陷，派 rel-swe
- 重跑輸出：全部 12 小項 FAIL，stub 依序收到 `['line1', "歷史不符：['line2']", ..., "歷史不符：['line6']"]`，第 2 行起 session history 紀錄不對；`/config` 行也不送給 stub。與 regress 報告一致（`history not match`）。
- 根因：sessionRecap / session history 記錄邏輯，第 2 訊息起歷史與 stub 送出內容不符（只保留第 1 行）。產品缺陷。

**D-086** → 產品缺陷，派 rel-swe
- 重跑輸出：FAIL 2a `~/.ommd.json projects.<cwd> enabledMcpjsonServers → 載入：已執行=True tool_result=['No such tool available: mcp. mcp is disabled for this session...']`；FAIL 3c `回答 y 後該會話載入（[]），下一個 -p 會話不再詢問即載入（[]）`。與 regress 報告一致。
- 根因：`enabledMcpjsonServers` 設定未生效導致 MCP 伺服器不載入；回答 y 後下一個 -p 會話仍重新詢問。產品 MCP 核准載入缺陷。

**D-100** → 產品缺陷，派 rel-swe
- 重跑輸出：FAIL f1a/f1b/f1c/f1d `managed {name, api_key}...：連線目標 user 層=無連線：ommd: connection error · retrying in 1s · attempt 1/10 ...`，對照（managed 只給 name）同樣 connection error，不應連 file 端點但卻嘗試連線。與 regress 報告一致。
- 根因：managed 層只給 api_key/沒有 endpoint 時，未正確阻止連線到 file 端點，仍重試連線。產品 managed 端點路由缺陷。

### 接下來待查（依使用者指定順序）

**D-036**（TIMEOUT，exit 124）：需重跑確認是 NIM 變慢還是 MCP 啟動逾時產品缺陷。
**D-079**（FAIL）：腳本/環境問題（mcp list 顯示 Pending approval 但 session 裡 mcp 被 disable），傾向不需修。
**D-123**（FAIL）：版本號格式問題（`0.0.0-main.g2398ecd5e` 不是 X.Y.Z），版本流程已停用，腳本問題，交 qa 改腳本。
**SA-013**（FAIL）：`--allowed-tools` / `--disallowed-tools` 權限規則，與 regress-20cdad62f 同一缺陷，已派 rel-swe-SA-013（`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-20cdad62f-rel-swe-SA-013.md`），不重複派工。

後續每查完一項再續寫本 Reply。
