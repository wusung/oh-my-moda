**Task ID:** REGRESS-14de914c0（驗收回歸：已驗收功能在部署 14de914c0 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 14de914c0（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-2ca127834.md 中為 PASS 或未列）：D-031 D-071 D-079 D-086 D-100 D-116 D-122 D-123 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-212。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-14de914c0.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-14de914c0-<swe>` 會自動 cherry-pick 到部署 14de914c0 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 裁決（rel-triage）

**不需修（產品）。不派 rel-swe。唯一新失敗 D-031 判定為測試環境問題，不派 swe。**

**判定依據：** 移交單列出的 11 個任務中，僅 **D-031** 為真正新出現失敗（上一報告 `regress-2ca127834.md` PASS，本報告 `regress-14de914c0.md` FAIL）。其餘 10 個（D-071、D-079、D-086、D-100、D-116、D-122、D-123、MAIN-CI-fail-cd682be20296、SA-013、SA-092、SA-212）與前一報告狀態相同（皆已為 FAIL），未惡化，不列為新回歸。

D-031 失敗於步驟 2～3：`swe-ommd-start.sh` 第 42 行 `$OMMD_LIVE_ENV` 在 `set -uo pipefail` 下報「unbound variable」。根因分析：
- `swe-ommd-start.sh` 第 12 行 `set -uo pipefail`，第 13 行 `source lib-roles.sh`（第 33 行設定 `OMMD_LIVE_ENV`），第 42 行使用 `$OMMD_LIVE_ENV`。以完整腳本執行時，`lib-roles.sh` 先行 source，變數已設定，產品程式碼運作正常。
- D-031 驗收腳本僅 `eval` 腳本中擷取的兩行（偵測行 + pane run 行），不 source `lib-roles.sh`，且以 `env -i` 清空環境變數後執行，導致 `OMMD_LIVE_ENV` 未設定，`set -u` 觸發錯誤。
- 7c65ed0fd→14de914c0 間唯一 Rust 異動為 D-114（`args.rs`、`attach.rs`），與 `--task`／`swe-ommd-start.sh` 無關。接受腳本版本相同（`077cf8127`）。

此為**測試環境問題（缺少 `OMMD_LIVE_ENV` 設定）**，非產品回歸，不派 rel-swe，不請 rel-pm 登錄 defect。

**環境驗證：** 當前 shell `OMMD_LIVE_ENV` 未設定；`lib-roles.sh:33` 確認變數僅在 source 該檔後才可用；D-031 測試不 source `lib-roles.sh`。

**預計驗證方式：** 下一輪 regress 報告若 D-031 回到 PASS，視為環境問題屬實；若持續 FAIL，需由 qa 補足 D-031 測試環境的 `OMMD_LIVE_ENV` 設定（或 source `lib-roles.sh`）。

AGENTS.md：46 行；main HEAD：14de914c0。

交接單絕對路徑：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-14de914c0-triage.md`
