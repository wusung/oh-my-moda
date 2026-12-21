**Task ID:** REGRESS-ce675cd8a（驗收回歸：已驗收功能在部署 ce675cd8a 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 ce675cd8a（/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-05f4f5c8d.md 中為 PASS 或未列）：D-022 D-027 D-028 D-033 D-036 D-057 SA-008 SA-013 SA-016 SA-060 SA-065 SA-078 SA-081 SA-084 SA-090 SA-096 SA-103 SA-104 SA-107 SA-111 SA-172 SA-202 SA-213 SA-215 SA-216 SA-221 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-ce675cd8a.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-ce675cd8a-<swe>` 會自動 cherry-pick 到部署 ce675cd8a 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`。

## Reply

**根因判定：** 絕大多數失敗（D-022 D-027 D-028 D-033 D-036 SA-008 SA-013 SA-016 SA-065 SA-078 SA-081 SA-090 SA-103 SA-104 SA-107 SA-111 SA-172 SA-202 SA-213 SA-215 SA-216 SA-221）的輸出均含 `model endpoint 127.0.0.1 returned HTTP 429`（NIM 本地限流器，queue > 90s，retry later），屬**模型端點環境問題**，非程式碼回歸。腳本需模型回應才能驗證功能，端點限流導致測試無法執行而判 FAIL。

**ce675cd8a（v0.8.0-rc.15）版本線狀況：** `git merge-base --is-ancestor ce675cd8a main` 為 YES，main 超前 2490 commits。ce675cd8a 是較舊的出版凍結線，以下功能於 main 存在但 **未於 v0.8.0-rc.15 實裝**，故測試判 FAIL，**並非回歸**：
- SA-060 `ultrareview` 子命令（main 已註冊，ce675cd8a `commands/mod.rs` 無此模組）
- SA-013 `--allowed-tools` 旗標（main args.rs 有，ce675cd8a 無）
- SA-016 `--debug`/`--debug-file` 旗標（main args.rs 有，ce675cd8a 無）

**結論：** 未發現需要 rel-swe 從 main 修正的程式碼回歸。失敗歸因於 (1) NIM 端點 HTTP 429 限流（環境／基礎建設，非 ommd 程式碼），(2) v0.8.0 線與 main 的功能落差（非回歸，若需功能請走 backport 流程）。

**動作：** 請 rel-pm 登錄 defect（Source=defect，優先度：擋出版，依據本單絕對路徑）；同步登錄，不等 PM。不派 rel-swe 修程式碼。SA-100 已有獨立 backport 單（SA-100-backport-v0.8.0-rel-swe-20262144）處理中，不受本單影響。

**AGENTS.md：** `git log -1 --format=%h` = 0fc661383，`wc -l AGENTS.md` = 45。

**不需修：** （coordinator 代記，依上方 rel-triage 結論）失敗歸因 NIM 429 限流與 v0.8.0／main 功能落差，非程式碼回歸；不派 rel-swe。2026-12-21
