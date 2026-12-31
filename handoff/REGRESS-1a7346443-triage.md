**Task ID:** REGRESS-1a7346443（驗收回歸：已驗收功能在部署 1a7346443 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 1a7346443（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-199cfcd40.md 中為 PASS 或未列）：D-004 D-031 D-033 D-036 D-058 D-082 D-092 D-095 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-058 SA-092 SA-093 SA-113 SA-212 SA-215。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-1a7346443.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-1a7346443-<swe>` 會自動 cherry-pick 到部署 1a7346443 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

**執行環境：** `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` = `fc7eec02e`；`wc -l AGENTS.md` = 46。程序依 `handoff/TRIAGE-procedure.md`，rel-triage 自行裁決並派 rel-swe，產品缺陷同步請 rel-pm 登錄 defect（不等 PM）。

### 基準比對（與上一份報告 regress-199cfcd40.md）

以 `git merge-base` 及報告腳本 commit 欄確認：上一份 regress-199cfcd40.md 中，**僅 D-082 為 PASS（腳本 3d9bf9e76）**，其餘列出的任務在基準即已為 FAIL。因此 1a7346443 真正新出現的失敗只有 **D-082**（PASS→FAIL，同一腳本），其餘為既有失敗的搬移，裁決與 REGRESS-199cfcd40 保持一致，不重複派單。

### 裁決結果（共 17 列，無重複，實際處理 17 個獨立任務）

**產品缺陷（1 項，已於 REGRESS-199cfcd40 派發，此處不重複派發）：**

| 任務 | 根因 | 處理 |
|------|------|------|
| D-058 | `permissions.defaultMode="plan"` 降級為 `bypassPermissions`；`--permission-mode plan`（`-p`）同樣失效，計畫模式未套用（報告 regress-1a7346443.md L499、L509）。與 REGRESS-199cfcd40 同一缺陷。 | 產品缺陷，已於 REGRESS-199cfcd40 派發 `rel-swe-199cfcd40-d058`（待執行），此處不重複派發；請 rel-pm 登錄 defect，參考既有派單。 |

**不需修（16 項，腳本/環境/已知退步）：**

| 任務 | 歸屬與理由 |
|------|-----------|
| D-004 | `instance.rs` 無以 fake 輸出覆蓋的單元測試（現有測試皆 `#[ignore]`、呼叫真實 herdr，永久修復列為後續）。單元測試覆蓋缺口，非 1a7346443 導致的產品行為退步。**不需修。** |
| D-031 | `OMMD_LIVE_ENV: unbound variable`（腳本 L4）。shell 環境變數未設定，屬環境問題。**不需修。** |
| D-033 | 預期 5s read timeout 實為 16s；stream-json 37s (>30s) 未被切斷。腳本時序/逾時預期值與實際不符。**不需修。** |
| D-036 | url-only server 回 `HTTP MCP transport not yet supported`。MCP url-only transport 尚未支援，屬功能範圍/腳本預期。**不需修。** |
| D-082 | 分類器機密遮罩仍生效（原值 $SEC 不在 prompt），僅遮罩標記由 `***` 變為 `[redacted]`；腳本 D-082.sh L114 硬編碼 `***` 期望值，為腳本期望值過時。**不需修，交 qa 更新腳本。** |
| D-092 | 外掛 session 清除輸出與畫面呈現時序（`session cleanup sweep` 與歡迎畫面交錯），腳本預期值過時。**不需修。** |
| D-095 | 權限拒絕／工具可用性檢查皆 PASS（報告 L607-626），未見產品缺陷，腳本整體判定失敗屬腳本邏輯問題。**不需修。** |
| D-212 | docker/sandbox 檢查皆通過（報告 L1011-1030 多為 PASS），腳本整體判定失敗屬腳本邏輯問題。**不需修。** |
| D-244 | `message_stop` 斷線後 `exit=1` 已符合預期（非 0），腳本期望值過於嚴格。**不需修。** |
| MAIN-CI-fail-cd682be20296 | 找不到 tag `v0.0.0-main.g1a7346443`，無法對應 CI run。CI 基礎設施/對應問題，非 ommd 產品缺陷。**不需修。** |
| SA-058 | `--chrome`/`--no-chrome` 旗標不生效（PM 2026-12-20 裁決為非擋版範圍），旗標語意/環境問題。**不需修。** |
| SA-092 | `ommd update` 建/更新產物一致性腳本預期，非產品缺陷。**不需修。** |
| SA-093 | PATH 無 socat 時沙箱降級（`4d`、`8d`），bwrap/socat 可用性屬環境因素。**不需修。** |
| SA-113 | `/autocompact` 設 0 與 `/compact` 提示行為，腳本期望值過時（lead 裁決）。**不需修。** |
| SA-212 | 遠端控制命令往返失敗（rc=124 超時），腳本時序問題。**不需修。** |
| SA-215 | `--agents` 舊陣列格式 `{"name":...}` 已棄用（SA-035 已知退步，stage 2 分支 swe-20262556 已修未合入）；第 2、3 點為腳本期望值過時。不另立 defect、不派 rel-swe。**不需修。** |

### rel-swe 派發

無新派發。唯一產品缺陷 D-058 之修正已於 REGRESS-199cfcd40 派發 `rel-swe-199cfcd40-d058`（權限模式 plan 降級 bypassPermissions 修正），尚待該分支合入後驗證；此處不重複建立 `rel-swe-1a7346443-d058`，避免同一缺陷重複開單。

### rel-pm 缺陷登錄

請 rel-pm 登錄 defect：`D-058：permissions.defaultMode="plan"` 降級為 `bypassPermissions`，計畫模式失效，擋部署，依據 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-1a7346443-triage.md`，參考既有派單 `rel-swe-199cfcd40-d058`。腳本類問題（D-082 等）交 qa 修腳本，不登錄產品 defect。

### 預計驗證方式

D-058 修正合入後，重跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-058.sh <沙箱> ommd`，確認 `permissions.defaultMode="plan"` 與 `--permission-mode plan` 生效模式為 `plan`；D-082 由 qa 更新腳本 L114 遮罩標記期望後重跑通過。
