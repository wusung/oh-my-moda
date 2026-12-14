**Task ID:** REGRESS-2cd2ab35（驗收回歸：已驗收功能在部署 2cd2ab35 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 2cd2ab35（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-d7467374.md 中為 PASS 或未列）：D-005。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-2cd2ab35.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-2cd2ab35-<swe>` 會自動 cherry-pick 到部署 2cd2ab35 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**判定：REGRESS-2cd2ab35 無產品回歸；D-005 新失敗屬驗收腳本問題，交 qa 修腳本。**

**根因：** D-005.sh 第 2 步驟在本機執行 `cargo test --workspace`（`oh-my-moda/tests/acceptance/D-005.sh:42`），被 `scripts/py/cargo_gate.py` 擋下，輸出 `CARGO-GATE BLOCK test /home/ubuntu/Workspace/oh-my-moda/oh-my-moda` 並結束非零。該規則係使用者 2026-12-10 裁定：「oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行，本機不跑 cargo build／check／test／install／clippy」。D-005.sh 未隨 2cd2ab35 變更（腳本 commit `2476e1cb` 與基準 `regress-d7467374` 相同），故「新失敗」來自環境/腳本規則變更，非產品程式碼回歸。

**基準對照：** `regress-d7467374.md` 中 D-005 為 `PASS 8 FAIL 0 SKIP 1`；其餘 14 個 FAIL（D-018、D-023、SA-001、SA-016、SA-018、SA-062、SA-063、SA-153、SA-200、SA-202、SA-203、SA-204、SA-207、SA-210）在基準即已失敗，非本次新出現，不擋本次出版判定。（D-018、D-023、SA-016、SA-200、SA-210 等自註「尚未驗收通過，不擋正式版」，亦不屬回歸範圍。）

**歸屬與處置：** qa 已修 `D-005.sh`（commit `c4333f48`，改以 CI 結果判定 cargo test，不在本機跑 cargo），並已 commit 至主線。強制重跑 `2cd2ab35` 部署回歸（`bash scripts/regress-acceptance.sh --force`）結果：`REGRESS FAIL 2cd2ab35 14`（D-005 已不列為新失敗；其餘 14 個為基準 `regress-d7467374.md` 已有的預先失敗，非新出現）。`release.sh --promote-check` 結果：`PCHECK 0.5.0 mainline OK 0.5.0-rc.3 2cd2ab35`，v0.5.0 唯一卡點已解除。不派 `rel-swe`，無主程式碼變更，無需開 worktree/PR。

**不需修：** 主程式碼無回歸，D-005 本身不須修程式碼；僅腳本需改（qa 已完成）。不派 rel-swe，無主程式碼變更，無需開 worktree/PR。

main 目前雜湊：`8efea4cd`；`wc -l AGENTS.md`：45。