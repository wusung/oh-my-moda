**Task ID:** REGRESS-ea688b711（驗收回歸：已驗收功能在部署 ea688b711 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 ea688b711（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-106ba9f35.md 中為 PASS 或未列）：SA-081 SA-197。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-ea688b711.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-ea688b711-<swe>` 會自動 cherry-pick 到部署 ea688b711 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**根因：**

1. **SA-081（ommd 程式缺陷，需修）**：FAIL 3 `code=124`。腳本執行 `ommd --fork-session -p "test"`（無 `--resume`/`--continue`），`app.rs:273-277` 輸出警告 `Warning: --fork-session has no effect without --resume or --continue` 後**不退出**（註釋 "Don't exit, just ignore the fork_session flag"），程式繼續運行被 `timeout 20` 殺掉，退出碼 124 而非預期的 0。FR-061-01 要求：未搭配 `--resume`/`--continue` 時回報警告且退出碼 0，不建立新會話。缺陷在 `oh-my-moda/crates/oh-my-moda-cli/src/app.rs:273-277`，應在輸出警告後 `std::process::exit(0)`。

2. **SA-197（測試腳本 bug，交 qa 修腳本）**：FAIL 7 `symlink ommd-<uid>：未觀察到拒絕跟隨的警告`。SA-197.sh 條件 7 創建的 symlink 路徑錯誤：`ln -sfn "$root" "$linkroot"` 創建 `/tmp/ommd-sa197-linkroot-$$` → `/tmp/ommd-1000`，但 ommd `scratchpad.rs` 檢查的是 `uid_root = /tmp/ommd-<uid>/ommd-<uid>`（`/tmp/ommd-1000/ommd-1000`），兩路徑不匹配，ommd 無法偵測 symlink，故不輸出警告。這不是 ommd 缺陷（`scratchpad.rs:236-254` 的 symlink 防護邏輯正確），而是腳本條件 7 的路徑寫錯，應改為建立 `/tmp/ommd-<uid>/ommd-<uid>` 作為 symlink。

**歸屬：**
- SA-081：ommd CLI 程式缺陷，派 rel-swe 從 main 修 `app.rs:273-277`，輸出警告後退出碼 0。
- SA-197：驗收腳本 SA-197.sh 條件 7 路徑 bug，交 qa 修腳本（下次驗收時重寫）。

**裁決：**
- SA-081：需要修。派 rel-swe 開 `REGRESS-ea688b711-swe-<n>` 從 main 修 `oh-my-moda/crates/oh-my-moda-cli/src/app.rs:273-277`，在 `eprintln!("Warning: ...")` 後加 `std::process::exit(0)`；完成後 `backport-register.sh --seal <分支>`，release.sh 下一輪合併到 ea688b711 的待正式線；同一修正 forward-merge 到 main。
- SA-197：**不需修 ommd**。SA-197.sh 條件 7 symlink 路徑錯誤，交 qa 修腳本。ommd `scratchpad.rs` symlink 防護邏輯正確，不需改程式碼。

**交接單絕對路徑：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-ea688b711-triage.md`

**預計驗證方式：**
- SA-081：重跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-081.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`，預期 FAIL 3 變為 PASS（退出碼 0）。
- SA-197：qa 修正 SA-197.sh 條件 7 的 symlink 路徑後重跑，預期 FAIL 7 變為 PASS。
