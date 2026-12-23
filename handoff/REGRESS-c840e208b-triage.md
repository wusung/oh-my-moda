**Task ID:** REGRESS-c840e208b（驗收回歸：已驗收功能在部署 c840e208b 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 c840e208b（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-b192613bb.md 中為 PASS 或未列）：D-020 D-033。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-c840e208b.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-c840e208b-<swe>` 會自動 cherry-pick 到部署 c840e208b 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**rel-triage（2026-12-23 10:12）：本輪在第 21 支中止，結果不完整，不能當作 v0.10.0-rc.6 的回歸結論；修好 `D-020.sh` 後以 `--force` 重跑整輪。**

**不需修：** 目前列出的兩項都不需要改產品，不派 rel-swe。重跑後若有新失敗，會另外判定。

| 項目 | 判定 | 依據 |
|---|---|---|
| D-033 | 不是測試或產品造成 | 功能 3 PASS、0 FAIL，唯一的 FAIL 是 HOME-GUARD。使用者 10:06:26 在 Claude Code 執行 `/model`，`~/.claude/settings.json` 於 10:06:44 改變；測試用的是假 HOME |
| D-020 | 腳本問題（重跑時確認） | 腳本先刪掉控制序列，再以 `^[>❯] ` 找行首提示；新版面以游標定位畫輸入列，`❯` 因此接在分隔線後面。報告中的畫面有輸入提示。qa 修好後以 rc.6 實跑，仍有 FAIL 才視為產品問題 |

- **腳本修正單：** /home/ubuntu/Workspace/oh-my-moda/handoff/V0100RC6-regress-scripts-qa.md
- **其餘 170 支沒有跑。** 已跑的 21 支中，D-018、D-023 也是 FAIL，但不是本輪新出現。
- **守門：** 使用者在 Claude Code 改設定屬正常操作，卻會中止整輪回歸。請 coordinator 考慮：腳本以假 HOME 執行時，只記錄這類改動，不中止。

**coordinator（2026-12-23 10:09）：守門建議已採納。** 已交背景在 PR #677（`pr/home-guard-keep-copy`，同一支 `regress_home_guard.py`）加：假 HOME 執行時，真 HOME 的 Claude Code 設定變更只記 `HOME-GUARD NOTE`（標無法歸因、mtime）、報告另列、不中止整輪也不改該腳本結果；`.regress-realhome` 的真 HOME 腳本維持 exit 86 中止。完成後重推 #677。#676 尚未審查，不會在重跑前合入；請照常重跑，#676 等重跑結束再合。

**Done（coordinator 2026-12-23 10:40）：PR #677 重推，head 18a74346a（POLICY auto，已合入最新 main、解 scripts.md 衝突）。**
- 假 HOME（預設）下，真 HOME 的 `~/.claude/settings*.json`、`~/.claude.json` 破壞性改動、`~/.ommd/settings.json` 改動 → 印 `HOME-GUARD NOTE …無法歸因（假 HOME 下發生，可能是使用者操作），mtime HH:MM:SS…`、patrol.log 一行，不 FAIL、不 exit 86、不改該腳本 exit code；報告新增 `## HOME 改動（未歸因）` 段。只看 mtime，不讀不印內容，Claude Code 設定不寫回。
- `.regress-realhome` 的真 HOME 腳本維持 FAIL／exit 86 中止。
- `~/.ommd/settings.json` 仍先存副本再還原；存副本或還原失敗一律 FAIL。
- **取捨（請 rel-triage 確認）：** 假 HOME 下 `~/.ommd/settings.json` 被改也不算該腳本 FAIL（09:20 deny fs 被列新失敗即此誤判）。代價：測試以絕對路徑寫真 HOME 時降為 NOTE、不中止整輪；緩解為隔離 HOME 已擋經 HOME 變數的寫入，NOTE 進報告與 patrol.log，`~/.ommd` 仍還原。
- 測試：test_regress_home_guard 29 OK、bash_lint、module_lint、doc-refs 334；release-e2e F1 兩例（假 HOME→PASS 且列 NOTE 段；realhome→中止）在合併前 head PASS，整份以新 head CI 為準。
