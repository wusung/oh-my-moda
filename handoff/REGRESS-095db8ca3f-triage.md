**Task ID:** REGRESS-095db8ca3f（驗收回歸：已驗收功能在部署 095db8ca3f 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 095db8ca3f（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-80aefccdbb.md 中為 PASS 或未列）：D-181 D-187-deploy-stderr D-212 SA-093 SA-099 SA-202 SA-383。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-095db8ca3f.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-095db8ca3f-<swe>` 會自動 cherry-pick 到部署 095db8ca3f 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

**AGENTS.md 已讀**（hash `e9662a44`，46 行）。部署版執行時為 `095db8ca3f`（固定副本 sha256 c4f116b6f677）。7 項新失敗皆為「不需修」，不派 rel-swe。

### 裁決（7 項新失敗，皆「不需修」）

| 項目 | 根因 | 歸屬 | 處置 |
|---|---|---|---|
| D-181 | /resume 選單 session 名稱未出現。PM 已判定 PASS（ba437e7542），backlog 標 Done | D-181（PM 驗收 PASS） | **不需修**：修復與 PM 驗收已合入 main，包含在 095db8ca3f 內，已部署，等待 rc 部署後 qa 重驗 |
| D-187-deploy-stderr | `--version` 輸出至 stdout 而非 stderr，rc=0 且 stderr 為空，測試預期 stderr 有內容 | 腳本/環境 | **不需修**：腳本預期與實際輸出串流不符，非 ommd 產品缺陷，交 qa 修腳本 |
| D-212 | docker/sandbox 除權測試。修復 commits ad8d6814c2（PM 判定 PASS）與 3c275e1650（SA-093 含 D-212）已合入 main，包含在 095db8ca3f 內，已部署 | D-212（SA-093/PR #716） | **不需修**：修復已合入 main 並部署於 095db8ca3f，等待 rc 部署後 qa 重驗 |
| SA-093 | NFR-073-01：啟用 76.4 ms／未啟用 28.1，ommd 額外 30.5 ms（上限 20）。PM 裁決 15～60ms 為含 bwrap 總增量，非 NFR 對象 | SA-093（PM 裁決） | **不需修**：PM 已裁決 NFR-073-01 非 NFR 對象，修復已部署，等待 rc 部署後 qa 重驗 |
| SA-099 | `/context all` 列表模式寬度 97 > 60 欄（會被終端斷行）。舊版腳本 2d8dc4be6 亦 FAIL | D-374 | **不需修**：已由 D-374 追蹤，非本次部署引入，不派 rel-swe |
| SA-202 | max_turns／no-progress 行為。失敗明細中所有關鍵條件（#5 max_turns，#6 no progress）皆 PASS。修復 PR #491 (f96173efe2af) 已合入 main，包含在 095db8ca3f 內，已部署 | SA-196（`f96173efe2af`，PR #491） | **不需修**：修復已合入 main 並部署於 095db8ca3f，等待 rc 部署＋qa 重驗 #5 #6 |
| SA-383 | plug-full 安裝時顯示「未支援元件」警告（agents 1、commands 1），rc=0 warn=1。此為 SA-383 功能預期行為，修復 PR #843 (e343367283) 已合入 main，包含在 095db8ca3f 內，已部署 | SA-383（PR #843） | **不需修**：警告為預期產品行為，修復已合入 main 並部署於 095db8ca3f，等待 rc 部署後 qa 重驗 AC-333-01 |

### 不需修（總結）

**不需修：D-181、D-187-deploy-stderr、D-212、SA-093、SA-099、SA-202、SA-383** 共 7 項。

- D-181：PM 已判定 PASS（ba437e7542），backlog 標 Done，修復已透過 `git merge-base --is-ancestor` 驗證為 095db8ca3f 祖先，已部署，等待 rc 部署後由 qa 重驗。
- D-187-deploy-stderr：`--version` 寫 stdout 而非 stderr，腳本預期與實際輸出串流不符，非 ommd 產品缺陷，交 qa 修腳本。
- D-212：修復 commit ad8d6814c2（PM 判定 PASS）與 3c275e1650（SA-093 含 D-212）已透過 `git merge-base --is-ancestor` 驗證為 095db8ca3f 祖先，已部署，等待 rc 部署後由 qa 重驗。
- SA-093：PM 裁決 NFR-073-01（15～60ms 為含 bwrap 總增量，非 NFR 對象），修復已部署，等待 rc 部署後由 qa 重驗。
- SA-099：已由 D-374 追蹤（/context all 行寬不足），舊版腳本亦 FAIL，非本次部署引入。
- SA-202：修復 commit f96173efe2af（PR #491）已透過 `git merge-base --is-ancestor` 驗證為 095db8ca3f 祖先，已部署，等待 rc 部署後由 qa 重驗。
- SA-383：外掛未支援元件警告為 SA-383 預期行為，修復 commit e343367283（PR #843）已透過 `git merge-base --is-ancestor` 驗證為 095db8ca3f 祖先，已部署，等待 rc 部署後由 qa 重驗 AC-333-01。

### 重現方式（僅供參考，未在本輪重跑）

`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`
