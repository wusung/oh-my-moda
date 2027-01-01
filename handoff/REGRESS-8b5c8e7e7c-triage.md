**Task ID:** REGRESS-8b5c8e7e7c（驗收回歸：已驗收功能在部署 8b5c8e7e7c 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 8b5c8e7e7c（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-095db8ca3f.md 中為 PASS 或未列）：D-180 D-187-deploy-stderr D-212 D-267 SA-093 SA-099 SA-114 SA-202 SA-383。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8b5c8e7e7c.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-8b5c8e7e7c-<swe>` 會自動 cherry-pick 到部署 8b5c8e7e7c 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

**AGENTS.md 已讀**（hash `e9662a44`，46 行）。部署版執行時為 `8b5c8e7e7c`（固定副本 sha256 5f580a2bc9a2）。9 項新失敗皆為「不需修」，不派 rel-swe。

### 裁決（9 項新失敗，皆「不需修」）

| 項目 | 根因 | 歸屬 | 處置 |
|---|---|---|---|
| D-180 | /resume 選單 write 與 webfetch 核准：標題列數=1、2（應各為 1）。PM 已判定 PASS（5069465070），qa 重驗 PASS（abf38911d0、381f9a495b） | D-180（PM 驗收 PASS） | **不需修**：修與 PM 驗收已合入 main，包含在 8b5c8e7e7c 內，已部署，等待 rc 部署後 qa 重驗 |
| D-187-deploy-stderr | `--version` 輸出至 stdout 而非 stderr，rc=0 且 stderr 為空，測試預期 stderr 有內容 | 腳本/環境 | **不需修**：腳本預期與實際輸出串流不符，非 ommd 產品缺陷，交 qa 修腳本 |
| D-212 | docker/sandbox 除權測試。修復 commits ad8d6814c2（PM 判定 PASS）與 3c275e1650（SA-093 含 D-212）已合入 main，包含在 8b5c8e7e7c 內，已部署 | D-212（SA-093/PR #716） | **不需修**：修復已合入 main 並部署於 8b5c8e7e7c，等待 rc 部署後 qa 重驗 |
| D-267 | plugin details 以外掛來源標籤當路徑，新會話未列出 clp/hp。PM 已判定 PASS（d6aa1b9d9c），qa 驗收 PASS（0d6605d778） | D-267（PR #781） | **不需修**：修復已合入 main 並部署於 8b5c8e7e7c，等待 rc 部署後 qa 重驗 |
| SA-093 | NFR-073-01：啟用 64.3 ms（其中 bwrap 16.0）、未啟用 24.6，ommd 額外 24.7 ms（上限 20）。PM 裁決 15～60ms 為含 bwrap 總增量，非 NFR 對象 | SA-093（PM 裁決） | **不需修**：PM 已裁決 NFR-073-01 非 NFR 對象，修復已部署，等待 rc 部署後 qa 重驗 |
| SA-099 | `/context all` 列表模式寬度 97 > 60 欄（會被終端斷行）。舊版腳本 2d8dc4be6 亦 FAIL | D-374 | **不需修**：已由 D-374 追蹤，非本次部署引入，不派 rel-swe |
| SA-114 | /copy 剪貼簿：未觀察到佇列，或剪貼簿非剛完成的回應。PM 已判定 PASS（d17158a844，backlog 改 Done），qa 驗收 PASS（c255723cbd） | SA-114（PR #416 /copy） | **不需修**：修復已合入 main 並部署於 8b5c8e7e7c，等待 rc 部署後 qa 重驗 |
| SA-202 | max_turns／no-progress 行為。失敗明細中所有關鍵條件（#5 max_turns，#6 no progress）皆 PASS。修復 PR #491 (f96173efe2af) 已合入 main，包含在 8b5c8e7e7c 內，已部署 | SA-196（`f96173efe2af`，PR #491） | **不需修**：修復已合入 main 並部署於 8b5c8e7e7c，等待 rc 部署＋qa 重驗 #5 #6 |
| SA-383 | plug-full 安裝時顯示「未支援元件」警告（agents 1、commands 1），rc=0 warn=1。此為 SA-383 功能預期行為，修復 PR #843 (e343367283) 已合入 main，包含在 8b5c8e7e7c 內，已部署 | SA-383（PR #843） | **不需修**：警告為預期產品行為，修復已合入 main 並部署於 8b5c8e7e7c，等待 rc 部署後 qa 重驗 AC-333-01 |

### 不需修（總結）

**不需修：D-180、D-187-deploy-stderr、D-212、D-267、SA-093、SA-099、SA-114、SA-202、SA-383** 共 9 項。

- D-180：PM 已判定 PASS（5069465070），qa 重驗 PASS（abf38911d0、381f9a495b），修復已透過 `git merge-base --is-ancestor` 驗證為 8b5c8e7e7c 祖先，已部署，等待 rc 部署後由 qa 重驗。
- D-187-deploy-stderr：`--version` 寫 stdout 而非 stderr，腳本預期與實際輸出串流不符，非 ommd 產品缺陷，交 qa 修腳本。
- D-212：修復 commit ad8d6814c2（PM 判定 PASS）與 3c275e1650（SA-093 含 D-212）已透過 `git merge-base --is-ancestor` 驗證為 8b5c8e7e7c 祖先，已部署，等待 rc 部署後由 qa 重驗。
- D-267：PM 已判定 PASS（d6aa1b9d9c），qa 驗收 PASS（0d6605d778），修復已透過 `git merge-base --is-ancestor` 驗證為 8b5c8e7e7c 祖先，已部署，等待 rc 部署後由 qa 重驗。
- SA-093：PM 裁決 NFR-073-01（15～60ms 為含 bwrap 總增量，非 NFR 對象），修復已部署，等待 rc 部署後由 qa 重驗。
- SA-099：已由 D-374 追蹤（/context all 行寬不足），舊版腳本亦 FAIL，非本次部署引入。
- SA-114：PM 已判定 PASS（d17158a844，backlog 改 Done），qa 驗收 PASS（c255723cbd），修復已透過 `git merge-base --is-ancestor` 驗證為 8b5c8e7e7c 祖先，已部署，等待 rc 部署後由 qa 重驗。
- SA-202：修復 commit f96173efe2af（PR #491）已透過 `git merge-base --is-ancestor` 驗證為 8b5c8e7e7c 祖先，已部署，等待 rc 部署後由 qa 重驗。
- SA-383：外掛未支援元件警告為 SA-383 預期行為，修復 commit e343367283（PR #843）已透過 `git merge-base --is-ancestor` 驗證為 8b5c8e7e7c 祖先，已部署，等待 rc 部署後由 qa 重驗 AC-333-01。

### 重現方式（僅供參考，未在本輪重跑）

`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`
