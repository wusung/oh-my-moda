**Task ID:** REGRESS-8c0ebc370（驗收回歸：已驗收功能在部署 8c0ebc370 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 8c0ebc370（/home/ubuntu/.cargo/bin/ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-ad6ab4dfb.md 中為 PASS 或未列）：D-026。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-8c0ebc370.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-8c0ebc370-<swe>` 會自動 cherry-pick 到部署 8c0ebc370 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> /home/ubuntu/.cargo/bin/ommd`。

## Reply

**不需修：** D-026 不是 8c0ebc370（rc.5）造成的回歸，ommd 行為與 PM 裁決一致；不派 rel-swe、不擋 v0.8.0。只需 qa 依 PM 裁決更新腳本。（triage，2026-12-20）

- 「新出現」的原因是腳本換了：上一輪 regress-ad6ab4dfb 用舊腳本 9114c8267（4 項全 SKIP），qa 在 05:52 以 a35d82f90 補了黑箱測試。
- 唯一 FAIL 是 4b：`--continue` 在 task 不符的目錄回 `Error: no recent session to continue`、exit 1、0 次模型請求，腳本預期 exit 2。PM 06:26:20 已在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-026.md 裁決：#4b 不計入 FAIL，並修正 AC 解讀。`--continue` 沒有指定會話，`most_recent_for_cwd` 先把 task 不符的會話過濾掉，以 exit 1 回報沒有可續接的會話，與 Claude Code `claude -c` 一致；exit 2 只適用 `--session-id`／`--resume`（4a 已 PASS）。D-026 判定 ACCEPTANCE PASS。
- 待 qa 處理：`oh-my-moda/tests/acceptance/D-026.sh:91-94` 的 4b 改為預期 exit 1＋stderr 含 `no recent session`＋0 次模型請求。
- 腳本印出的觀察（被拒的 `--session-id` 會話檔仍被改寫 runs／last_used_unix）PM 已另登 D-046（Low），不在本單範圍。
- 本報告其餘 37 項 FAIL 在上一輪已是 FAIL（不是新出現），不在本單範圍。
