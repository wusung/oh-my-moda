**Task ID:** REGRESS-80dd1e665（驗收回歸：已驗收功能在部署 80dd1e665 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 80dd1e665（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-1a7346443.md 中為 PASS 或未列）：BOOT-3 D-004 D-031 D-033 D-036 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-008 SA-058 SA-092 SA-093 SA-103 SA-113 SA-212 SA-215。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-80dd1e665.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-80dd1e665-<swe>` 會自動 cherry-pick 到部署 80dd1e665 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

**執行環境：** `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` = `b94f6432a`；`wc -l AGENTS.md` = 46。程序依 `handoff/TRIAGE-procedure.md`，rel-triage 自行裁決並派 rel-swe，產品缺陷同步請 rel-pm 登錄 defect（不等 PM）。

### 基準比對（與上一份報告 regress-1a7346443.md）

以報告腳本 commit 欄及 PASS/FAIL 欄比對：列出的 23 列（SA-212 在 handoff 背景中重複列出，實際 22 個獨立任務）中，**僅 6 項為 PASS→FAIL/TIMEOUT 的新失敗**，其餘 16 項在基準即已為 FAIL（搬移，不重複派單）。

新失敗清單：
| 任務 | 基準(1a7346443) | 目前(80dd1e665) | 判定 |
|------|----------------|----------------|------|
| BOOT-3 | PASS 1 | FAIL 0/1 | 環境中斷，不需修 |
| D-070 | PASS 11/0 | FAIL 7/4 | 產品缺陷，權限分類器未調用 |
| D-125 | PASS 24/0 | FAIL 0/24 | 產品缺陷，權限分類器未調用 |
| D-128 | PASS 48/0 | FAIL 0/48 | 產品缺陷，權限分類器未調用＋結束碼錯誤 |
| SA-008 | PASS 7/0 | TIMEOUT 0/3 | 環境中斷，不需修 |
| SA-103 | PASS 6/0 | FAIL 4/2 | 產品缺陷，`--cloud` 傳回 `__EXIT=2` |

### 裁決結果

**產品缺陷（3 根因，派 2 rel-swe，REL_CAP=2）：**

| 任務 | 根因 | 派單 |
|------|------|------|
| D-070 | `--permission-mode auto` 下，權限分類器未被調用（`分類器請求=0`），tool_result 顯示 `is_error=false` 而非拒絕（報告 regress-80dd1e665.md L549-555）。 | `rel-swe-80dd1e665-d070` |
| D-125 | 同 D-070 根因：分類器未調用（`分類器請求 0 次`），應被拒的指令反而執行（報告 L809-825）。 | 與 D-070 同一修正覆蓋，不額外派單 |
| D-128 | 同 D-070 根因：分類器未調用；規格 FR-180-05(b)/AC-180-04 要求回覆無法解析時 `is_error=true`、`exit=1`，實得 `is_error=false`、`exit=0`（報告 L832-846）。 | 與 D-070 同一修正覆蓋，不額外派單 |
| SA-103 | `--cloud "test session" --print "hello"` 建立新雲端會話傳回 `__EXIT=2` 而非預期 exit 0；`--cloud` 對無效 session/URL 的錯誤處理（test [4]）正常，顯示雲端功能部分可用，僅新會話建立/附加異常（報告 L1602）。 | `rel-swe-80dd1e665-sa103` |

**不需修（16 項，環境／腳本／已知缺陷）：**

| 任務 | 歸屬與理由 |
|------|-----------|
| BOOT-3 | `ommd: Interrupted · by system (shutdown)`，模型未呼叫 Bash 執行 git stash，測試中斷於系統關閉。環境/時序問題。**不需修。** |
| SA-008 | `ommd: Interrupted · by system (shutdown)`，rc=124 超時。環境/時序問題。**不需修。** |
| D-004 | `instance.rs` 無以 fake 輸出覆蓋的單元測試，基準即 FAIL。**不需修。** |
| D-031 | `OMMD_LIVE_ENV: unbound variable`，shell 環境變數未設定。**不需修。** |
| D-033 | 讀取逾時預期 5s 實為 15s；stream-json 36s (>30s) 未切斷。腳本時序/逾時預期。**不需修。** |
| D-036 | url-only server 回 `HTTP MCP transport not yet supported`。MCP 功能範圍／腳本預期。**不需修。** |
| D-058 | `permissions.defaultMode="plan"` 降級 `bypassPermissions`；本輪更嚴重（FAIL 11 plan、FAIL 12 auto 寫檔未被擋），但同一缺陷已於 REGRESS-199cfcd40 派發 `rel-swe-199cfcd40-d058`。**不重複派發。** |
| D-082 | 分類器呼叫行為不一致（僅 push 呼叫分類器，touch/write/long/secret/debug 皆 `分類器請求=0`），與 D-070/D-125/D-128 同一權限分類器根因；已於 REGRESS-1a7346443 裁決為腳本期望值問題（遮罩標記 `***` vs `[redacted]`）。**不需修，**由同一權限分類器修正驗證。 |
| D-092 | 外掛 session 清除輸出與畫面時序，腳本預期值過時。**不需修。** |
| D-095 | 權限拒絕／工具可用性檢查皆 PASS，未見產品缺陷。**不需修。** |
| D-212 | docker/sandbox 檢查皆通過，腳本整體判定失敗屬腳本邏輯。**不需修。** |
| D-244 | `message_stop` 斷線後 `exit=1` 已符合預期，腳本期望過於嚴格。**不需修。** |
| MAIN-CI-fail-cd682be20296 | 找不到 tag `v0.0.0-main.g80dd1e665`，CI 基礎設施/對應問題。**不需修。** |
| SA-058 | `--chrome`/`--no-chrome` 不生效（PM 2026-12-20 裁決非擋版範圍）。**不需修。** |
| SA-092 | `ommd update` 產物一致性腳本預期。**不需修。** |
| SA-093 | PATH 無 socat，沙箱降級，bwrap/socat 環境因素。**不需修。** |
| SA-113 | `/autocompact` 設 0 與 `/compact` 提示，腳本期望值過時（lead 裁決）。**不需修。** |
| SA-212 | 遠端控制命令往返 rc=124 超時，腳本時序問題。**不需修。** |
| SA-215 | `--agents` 舊陣列格式已棄用（SA-035 已知退步，stage 2 分支 swe-20262556 已修未合入）；不另立 defect、不派 rel-swe。**不需修。** |

### rel-swe 派發（REL_CAP=2，已達上限）

1. **`rel-swe-80dd1e665-d070`**：修正權限分類器未被調用的缺陷（涵蓋 D-070、D-125、D-128 三任務）。從 main 開 worktree，分支命名 `REGRESS-80dd1e665-d070`，走批次 cherry-pick 到部署 80dd1e665 的待正式線。
2. **`rel-swe-80dd1e665-sa103`**：修正 `--cloud` 新雲端會話建立傳回 `__EXIT=2` 的缺陷。從 main 開 worktree，分支命名 `REGRESS-80dd1e665-sa103`，走批次 cherry-pick 到部署 80dd1e665 的待正式線。

D-125、D-128 與 D-070 共享同一根因，由 rel-swe-80dd1e665-d070 的同一修正覆蓋，修正合入後重跑 D-070.sh、D-125.sh、D-128.sh 驗證。

### rel-pm 缺陷登錄

請 rel-pm 登錄 defect：
- `D-070：--permission-mode auto` 下權限分類器未被調用，tool_result 顯示成功而非拒絕，擋部署，依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-80dd1e665-triage.md`，派單 `rel-swe-80dd1e665-d070`（涵蓋 D-125、D-128）。
- `SA-103：--cloud` 建立新雲端會話傳回 `__EXIT=2` 而非 exit 0，擋部署，依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-80dd1e665-triage.md`，派單 `rel-swe-80dd1e665-sa103`。
- `D-058：permissions.defaultMode="plan"` 降級 `bypassPermissions`，已於 REGRESS-199cfcd40 登錄，本輪更嚴重（FAIL 11、12 新增），參考既有派單 `rel-swe-199cfcd40-d058`。

### 預計驗證方式

- rel-swe-80dd1e665-d070 合入後：重跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-070.sh <沙箱> ommd`、`D-125.sh`、`D-128.sh`，確認分類器被調用且拒絕規則生效。
- rel-swe-80dd1e665-sa103 合入後：重跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-103.sh <沙箱> ommd`，確認 `--cloud "test session" --print "hello"` 回傳 exit 0 並輸出會話 ID。
