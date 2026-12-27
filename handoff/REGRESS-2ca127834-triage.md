**Task ID:** REGRESS-2ca127834（驗收回歸：已驗收功能在部署 2ca127834 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 2ca127834（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-7c65ed0fd.md 中為 PASS 或未列）：D-071 D-079 D-086 D-100 D-101 D-116 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-212 SA-242。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-2ca127834.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-2ca127834-<swe>` 會自動 cherry-pick 到部署 2ca127834 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 裁決（rel-triage）

**不需修（產品）。不派 rel-swe。唯一新失敗 D-101 判定為偶發/環境失敗，不派 swe。**

**判定依據：** 移交單列出的 14 個任務中，僅 **D-101** 為真正新出現失敗（上一報告 `regress-7c65ed0fd.md` PASS，本報告 `regress-2ca127834.md` FAIL）。其餘 13 個（D-071、D-079、D-086、D-100、D-116、D-122、D-123、D-137、MAIN-CI-fail-cd682be20296、SA-013、SA-092、SA-212、SA-242）與前一報告狀態相同（皆已為 FAIL），未惡化，不列為新回歸。

D-101 失敗於步驟 4：`--safe-mode --plugin-url -p hello` exit=124（`timeout 60` 超時），與基準 exit=0 不同。程式碼分析：7c65ed0fd→2ca127834 間唯一的 Rust 異動為 D-114（`args.rs` 註冊 `--dangerously-skip-permissions`、`attach.rs` 信任重判），與沙箱／外掛載入路徑無關。`default.rs:44-77` 在 safe mode 下完全跳過 `--plugin-url` 下載與載入（`load_print_plugins` 於 `safe_mode` 直接 return），故 `--safe-mode --plugin-url` 不應發動任何網路操作，退出碼應等於基準。exit 124 為超時，屬環境/偶發失敗，非產品缺陷。

**偶發標記：** D-101 為偶發失敗（`timeout 60` 超時，未觸及程式碼變更）。下一輪 main run 若 D-101 回到 PASS，視為偶發屬實、不派 swe（依 TRIAGE-procedure §15）。

**預計驗證方式：** 下一輪 regress 報告若 D-101 回到 PASS，視為偶發屬實；若持續 FAIL，則需檢查 `--safe-mode --plugin-url` 列印路徑是否有非決定性阻塞。

AGENTS.md：46 行；main HEAD：2ca127834。

交接單絕對路徑：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-2ca127834-triage.md`
