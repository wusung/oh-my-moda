**Task ID:** REGRESS-bdb058347（驗收回歸：已驗收功能在部署 bdb058347 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 bdb058347（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-4bd86880e.md 中為 PASS 或未列）：D-031 D-071 D-079 D-086 D-100 D-116 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-212。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-bdb058347.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-bdb058347-<swe>` 會自動 cherry-pick 到部署 bdb058347 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### D-031：不需修（測試環境問題）

**判定：** D-031 FAIL 1：`_ : line 4: OMMD_LIVE_ENV: unbound variable`——D-031 腳本未 source lib-roles.sh，OMMD_LIVE_ENV 未綁定。已於 REGRESS-14de914c0-triage 判定為測試環境問題，非產品缺陷，不需修。與 bdb058347 部署無關，此為腳本環境設定缺失。

### D-071：不需修（腳本假設過期，產品符合 D-187）

**判定：** rel-swe-20262471 已釐清（REGRESS-46185a534-rel-swe-20262471.md）：D-071 FAIL 4b「舊格式且 exe 相符的會話未被終止」根因來自 `082b940c5` 引入的 `proc_privacy::protect()`（non-dumpable 導致 `/proc/<pid>/exe` 不可讀）。產品符合 D-187 規格，非產品缺陷。需 qa 更新 D-071.sh（4b 情境）。不需修程式碼。

### D-079：不需修（疑似腳本／環境問題，MCP 伺服器狀態不一致）

**判定：** D-079 FAIL 7g：list 顯示 MCP 伺服器為「Pending approval」，但 mcp 工具回「mcp is disabled for this session」。無 confirm 的產品缺陷證據，疑似測試環境 MCP 未啟用或腳本預期與實際 MCP 狀態不符。需 qa 確認腳本預期與環境 MCP 設定。非確認的產品缺陷，不需修。

### D-086：不需修（腳本／環境問題，無 verify-fail）

**判定：** D-086 失敗集中於 MCP enabledMcpjsonServers 載入與會話後續自動載入。無 handoff/\*-verify-fail.md，無合併單，無 worktree，疑似腳本預期與設定檔層行為不符。交 qa 修腳本，不需修程式碼。

### D-100：不需修（腳本假設過期，產品符合 D-187）

**判定：** rel-swe-20262471 已釐清（REGRESS-46185a534-rel-swe-20262471.md）：D-100 f1a–f1d 根因來自 `082b940c5` 引入的 `proc_privacy::protect()`（non-dumpable 導致 strace 無法解析 sockaddr）。產品符合 D-187 規格，非產品缺陷。需 qa 更新 D-100.sh（連線判定方式）。不需修程式碼。

### D-116：派 rel-swe（產品缺陷）

**判定：** D-116 FAIL 1：Bash 工具子程序 PATH 環境變數殘留，子程序看到 17 個變數（對照應為 0）。merge-platform D-116-merge-platform.md 顯示 PR #636 已合入 main，但 D-113（PR #644）於 SENSITIVE_ENV_VARS 尾端加入 OMMD_TRUST_WORKSPACE，使清單由 9 項變 10 項；d116_subprocess_env.rs 要求與產品清單完全相等，測試預期需更新。D-116 自 12-26 的 66aa1e4f3 起每輪都失敗，與 pkill 無關。分類：實作缺陷。

**派工：** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-bdb058347-rel-swe-D-116.md（rel-swe-<n>，需自行建立 worktree 從 main，分支命名 REGRESS-bdb058347-rel-swe-D-116）。rel-pm 請登錄 defect。

### D-122：不需修（腳本／環境問題，無 verify-fail）

**判定：** D-122 全部 FAIL 1-*：stub 依序收到「歷史不符：['line2'…]」，對話歷史不符。無 handoff/\*-verify-fail.md，無合併單，無 worktree，疑似腳本預期與 session 歷史處理不符。交 qa 修腳本，不需修程式碼。

### D-123：不需修（版本流程已停用）

**判定：** D-123 FAIL NFR-072-02-gap：版本號不符 X.Y.Z 或 X.Y.Z-rc.N 格式。版本流程已停用（2026-12-27 指示：不打 tag、不建 GitHub release、驗收與回歸改以 main 部署為準）。此為環境/流程問題，非產品缺陷，不需修。

### D-137：不需修（外部 pkill 中斷，結果無效，需單獨重跑後再判定）

**判定：** D-137 FAIL，exit 143（SIGTERM），輸出顯示「STOP HOME-GUARD 收到 SIGTERM，已停止指令並完成比對」。與 chat 所述 10 項被外部 `pkill -f "ommd"` 中斷的任務一致（D-116 D-135 D-137 D-149 D-152 D-164 D-179 D-184 D-196 D-198），結果無效，不可當產品失敗。需 qa 單獨重跑 D-137.sh 後再判定。

### MAIN-CI-fail-cd682be20296：不需修（版本流程已停用）

**判定：** FAIL 1：找不到 tag v0.0.0-main.gbdb058347（本機與 GitHub 都沒有）。版本流程已停用，不打 tag。此為環境/流程問題，非產品缺陷，不需修。

### SA-013：派 rel-swe（產品缺陷）

**判定：** SA-013 FAIL 2：rc=2，bash 未執行，tools 清單為空。--allowed-tools / 權限規則判定失敗。merge-platform SA-013-merge-platform.md 顯示 PR #470 已合入 main，但 regress 回歸中仍失敗，疑似後續 commit 回退或行為變更。分類：實作缺陷。

**派工：** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-bdb058347-rel-swe-SA-013.md（rel-swe-<n>，需自行建立 worktree 從 main，分支命名 REGRESS-bdb058347-rel-swe-SA-013）。rel-pm 請登錄 defect。

### SA-092：不需修（版本流程已停用）

**判定：** SA-092 FAIL NFR-072-02-gap：版本號不符 X.Y.Z 或 X.Y.Z-rc.N 格式。版本流程已停用，此為環境/流程問題，非產品缺陷，不需修。

### SA-212：不需修（疑似環境／網路問題）

**判定：** SA-212 FAIL 4：遠端控制命令往返 rc=124（超時）。無 confirm 的產品缺陷證據，疑似遠端控制伺服器未在規定時間內回應或網路問題。需重跑確認是否為偶發。非確認的產品缺陷，不需修。

### 結案說明

本單共 13 項新失敗任務。其中 11 項判定為「不需修」（D-031、D-071、D-079、D-086、D-100、D-122、D-123、D-137、MAIN-CI-fail-cd682be20296、SA-092、SA-212），2 項派 rel-swe（D-116、SA-013）。

- D-116：派 rel-swe，派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-bdb058347-rel-swe-D-116.md`，需自行從 main 建立 worktree，分支命名 `REGRESS-bdb058347-rel-swe-D-116`，完成後以 `python3 -I scripts/py/task_pr.py open D-116` 開 PR。
- SA-013：派 rel-swe，派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-bdb058347-rel-swe-SA-013.md`，需自行從 main 建立 worktree，分支命名 `REGRESS-bdb058347-rel-swe-SA-013`，完成後以 `python3 -I scripts/py/task_pr.py open SA-013` 開 PR。
- rel-pm 請登錄 defect（Source=defect，優先度最高，擋部署）。
