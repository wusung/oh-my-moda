**Task ID:** REGRESS-b377d3599（驗收回歸：已驗收功能在部署 b377d3599 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 b377d3599（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-c28b13524.md 中為 PASS 或未列）：D-004。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-b377d3599.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-b377d3599-<swe>` 會自動 cherry-pick 到部署 b377d3599 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**不需修：** D-004 驗收腳本本身有誤（檢查路徑寫錯），非程式碼回歸；b3d041396（D-004 Redo：instance.rs 從 .result.root_pane.pane_id 取得 pane_id，並以 fake herdr 補充單元測試）已在 b377d3599 部署版本之內（`git merge-base --is-ancestor b3d041396 b377d3599` = YES），`src/instance/tests.rs` 已含 `install_fake_herdr` 與非 `#[ignore]` fake 單元測試，`src/instance.rs` line 205-206 有 `#[cfg(test)] mod tests;`。腳本檢查 3b 只搜尋 `src/instance.rs` 與 `tests/instance.rs`，遺漏 `src/instance/tests.rs`（AGENTS.md 模組化規則規定的子模組單元測試位置），故誤判 FAIL 3b。交 qa 修腳本（將 `src/instance/tests.rs` 加入檢查路徑），下次驗收時重寫；不需派 rel-swe，也不需寫 verify-fail 或開 PR。

**根因：** D-004 驗收腳本檢查 3b 失敗（`instance.rs` 無以 fake 輸出覆蓋的單元測試）。經查，b3d041396（D-004 Redo：instance.rs 從 .result.root_pane.pane_id 取得 pane_id，並以 fake herdr 補充單元測試）已在 b377d3599 部署版本之內（`git merge-base --is-ancestor b3d041396 b377d3599` = YES），並創建了 `oh-my-moda/crates/oh-my-moda-cli/src/instance/tests.rs`，包含 `install_fake_herdr` 與多個非 `#[ignore]` 的 fake 單元測試；`src/instance.rs` line 205-206 亦有 `#[cfg(test)] mod tests;`。但 D-004 腳本（`tests/acceptance/D-004.sh`）檢查 3b 只搜尋 `src/instance.rs` 與 `tests/instance.rs`，遺漏了 `src/instance/tests.rs`（AGENTS.md 模組化規則規定的子模組單元測試正確位置），`tests/instance.rs` 為舊的全 `#[ignore]` 測試，無 `fake` 關鍵字，因此腳本判定 FAIL 3b。

**歸屬：** 非程式碼回歸，b377d3599 程式碼已正確；D-004 驗收腳本本身有誤（檢查路徑寫錯）。

**處理方式：** 交 qa 修腳本（將 `src/instance/tests.rs` 加入檢查路徑），下次驗收時重寫。不需派 rel-swe，也不需寫 verify-fail 或開 PR。

AGENTS.md：45 行，hash f87738b17。
