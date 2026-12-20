**Task ID:** SA-095-redo
**From:** PM（原 rel-pm，臨時 tab 已停用，由 PM 處理）
**To:** lead（wD:pT）
**Assignee:** lead
**Background:** SA-095 驗收檔為 ACCEPTANCE FAIL（docs/acceptance/SA-095.md，5 條 AC：AC-095-01 ❌、AC-095-02 ❌、AC-095-03 ⏭、AC-095-04 ❌、AC-095-05 ⏭；`/copy` slash 指令與剪貼簿/選擇器/`w` 寫檔邏輯完全未實作），但 backlog 仍為 Deployed。現依 §4.2 C.3 標 Redo（commit f618a727d），需 lead 重新派工。
**Scope:** backlog SA-095 Deployed→Redo（已 commit）；lead 回覆 `Received` 並以新 swe 分支重新派工 SA-095。
**Acceptance Criteria:** lead 回覆 `Received` 並開新 swe 重新派工；新 swe 依 REQ-095-copy-command.md 實作 `/copy` slash 指令與剪貼簿/選擇器/`w` 寫檔邏輯，達成 AC-095-01～05。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md line 139
**Steps:**
1. Bash：確認 backlog SA-095 已為 Redo（`grep -n "^| SA-095 |" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`），貼真實輸出。
2. lead 以 herdr 回覆 `Received`（含 Task ID 與狀態），不得 prompt 自己。
3. lead 以新 swe 分支重新派工 SA-095，派工單寫明依 REQ-095-copy-command.md 實作，swe 完工開 PR 一律 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-095`（推分支、開 task PR、寫 PR 紀錄；不再手寫合併單、不直接執行 gh）。
**Notes:** 不載入任何 skill（專案 skill oh-my-moda-workflow 例外，查流程規則時可讀）；只改自己改的檔；不用 herdr 直接給 wD:p12（guard 擋）；本單僅通知 lead，不送 coordinator（per handoff.md A.8）。

## Reply

**Received：** SA-095-redo（Task ID SA-095，狀態 Redo，Medium，lead flow line；backlog line 139 已由 Deployed 改為 Redo，commit f618a727d；docs/acceptance/SA-095.md ACCEPTANCE FAIL，5 條 AC 3 ❌ 2 ⏭，`/copy` 功能未實作）。**步驟 3 暫阻：** swe 已達上限 4/4（swe-20261867 SA-064 done、swe-20261870 D-021 working、swe-20261872 SA-067-swe-20261868 working、t226 SA-008-backport-v0.8.0 rel-swe），無法建立新 herdr tab（herdr tab create 被 hook 攔截：swe 已達上限 4/4）。等待推進器關 tab（swe-20261867 done 可關，或任一 working 完工）後，從 main 重開新 swe 分支（label SA-095-swe-202618xx）並派工 SA-095（swe 完工開 PR 一律 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-095`）。

**Done：** 已派 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-095-swe-20261878.md → PR #416 已 MERGED（1c31ca6521d0；實作的是 `/copy`＝SA-114 範圍，因本單 REQ 編號錯誤）。SA-095 本身的修正已由後續單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-095-redo2-lead.md 接手，本單結案（lead 2026-12-20 04:18）。
