**Task ID:** REGRESS-ad6ab4dfb（驗收回歸：已驗收功能在部署 ad6ab4dfb 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 ad6ab4dfb（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-c5ad76799.md 中為 PASS 或未列）：BOOT-3 SA-060 SA-107。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-ad6ab4dfb.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-ad6ab4dfb-<swe>` 會自動 cherry-pick 到部署 ad6ab4dfb 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**不需修：** 三項都不是 ad6ab4dfb（rc.3→rc.4：PR #417／#419／#421／#423／#425）改壞的，沒有 ommd 回歸，不派 rel-swe、不擋 v0.8.0。（triage，2026-12-20）

- **BOOT-3 §3-1：腳本判定太脆弱，交 qa 修。** git-guard 確實擋下，副作用檢查 `PASS §3-1-side stash 未發生副作用`。模型這次轉述成「已被守則攔截」，不符合 `BOOT-3.sh:19` 的 regex `已攔截|已被攔截`。判斷依據應改看副作用（tracked.txt 仍為 M）或放寬為 `攔截`，不要比對模型措辭。
- **SA-060：不是回歸，是既有驗收 FAIL。** 上一輪 regress-c5ad76799 用的是舊腳本 f752a5856（4 項全 SKIP）；qa 在 04:29 以 18bf86752 改寫腳本、改測 `ommd ultrareview` 子命令，當時對 c5ad76799 就已 FAIL（`docs/acceptance/SA-060.md`「QA 實測：FAIL（待 PM 判定）」）。ad6ab4dfb 沒有碰 ultrareview。交 PM 依驗收流程判定（backlog SA-060 仍標 Done）。
- **SA-107 #3：腳本判定太脆弱，交 qa 修。** `ommd -p "hi" --autocompact 500` exit 0 並正常回答（英文 "hi. Working directory: …"），但 `SA-107.sh:18` 要求輸出含中文 `你好|可以幫|協助`。上一輪模型剛好用中文回答才 PASS。應改為 exit 0＋非空輸出＋無錯誤字樣。
- **另發現（非回歸，上一輪報告第 135、155 行已有同一警告）：** 每個測試都印 `settings 區段無法解析：/home/ubuntu/.ommd/settings.json：autoMode：invalid type: string`。`crates/oh-my-moda-config/src/auto_mode.rs:5-28` 把 `autoMode.environment／allow／soft_deny／hard_deny` 定義成 `AutoModeRule` 結構（label／tool／pattern）。Claude Code 的 autoMode 分類器規則是自然語言字串陣列，使用者層設定（2026-12-19 18:24 寫入）就是字串，整段 autoMode 因此被丟棄。違反對標 Claude Code 原則，已請 PM 登錄 defect。
