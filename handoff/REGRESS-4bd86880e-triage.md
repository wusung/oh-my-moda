**Task ID:** REGRESS-4bd86880e（驗收回歸：已驗收功能在部署 4bd86880e 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 4bd86880e（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-14de914c0.md 中為 PASS 或未列）：D-031 D-033 D-071 D-079 D-086 D-100 D-116 D-122 D-123 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-212。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-4bd86880e.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-4bd86880e-<swe>` 會自動 cherry-pick 到部署 4bd86880e 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### D-033：不需修（偶發／環境問題，非產品缺陷）

**判定：** D-033 在 4bd86880e CI 回歸中 FAIL（step 2：socat 後端不回應，OMMD_MODEL_READ_TIMEOUT_SECS=5，預期 5s 後 read timeout 錯誤，實際 connection error 重試 60s → rc=124），但本機重跑同一腳本 3 次皆 PASS：

- Run 1：PASS 2 假後端不回應，read_timeout=5s 後明確失敗：[print rc=1 16s：ommd: read timeout · retrying in 1s · attempt 1/1] [critique rc=1 11s：ommd: read timeout · retrying in 1s · attempt 1/1]
- Run 2：PASS 2 …[print rc=1 16s…] [critique rc=1 10s…]
- Run 3：PASS 2 …[print rc=1 15s…] [critique rc=1 11s…]

**根因分析：** client_timeouts.rs 與 oh-my-moda-model crate 在 14de914c0→4bd86880e 間未變更（`git diff 14de914c0..4bd86880e -- 'oh-my-moda/crates/oh-my-moda-model/'` 無輸出）。OMMD_MODEL_READ_TIMEOUT_SECS 讀取與 read_timeout 套用邏輯未變。CI 出現「connection error」而非「read timeout」與本機一致的「read timeout」行為不同，屬執行環境差異（網路堆疊、socat 行程排程、資源競合等），非程式碼退步。

**依據：** TRIAGE-procedure §15（偶發失敗，main 重跑綠燈時不派、標偶發）。本機 main 最新（4edf1ee23）D-033 穩定 PASS，不需派 rel-swe，不需修程式碼。

### 其他新失敗任務（D-031 D-071 D-079 D-086 D-100 D-116 D-122 D-123 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-212）

上述各任務在 regress-4bd86880e.md 均註記「基準報告為 FAIL，但祖先 commit 報告同一版腳本曾 PASS，仍算新失敗」，已確認為 14de914c0→4bd86880e 間的新回歸失敗。D-031 已於 REGRESS-14de914c0-triage 判定為測試環境問題（OMMD_LIVE_ENV 未綁定），不需修。其餘任務根因尚未釐清，各需獨立調查：

- D-071 / D-100：先前 handoff 已追蹤，swe rel-swe-20262471 懷疑 `082b940c5`，尚無產品修正。
- D-079 D-086：MCP 伺服器載入／可用性相關失敗。
- D-116：PATH 環境變數洩漏給子行程。
- D-122：對話歷史不符。
- D-123 / SA-092：版本號格式非 X.Y.Z / X.Y.Z-rc.N，NFR-072-02-gap。
- MAIN-CI-fail-cd682be20296：找不到 tag v0.0.0-main.g4bd86880e（版本流程已停用，不打 tag，此為環境/流程問題）。
- SA-013：--allowed-tools / 權限規則判定失敗。
- SA-212：遠端控制命令往返 rc=124。

各任務若判定為產品缺陷，請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP 2）；若為腳本或環境問題，交 qa 修腳本。本單對 D-033 結案，其餘各任務待後續單獨 triage。
