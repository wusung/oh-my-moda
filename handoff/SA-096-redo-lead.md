**Task ID:** SA-096-redo
**From:** PM（原 rel-pm，臨時 tab 已停用，由 PM 處理）
**To:** lead（wD:pT）
**Assignee:** lead
**Background:** SA-096 驗收檔為 ACCEPTANCE FAIL（docs/acceptance/SA-096.md，6 條 AC 全 ⏭ SKIP：非互動 CLI 無法黑箱狀態列驗證；qa 宣稱 `PASS（待 PM 判定）`，但無任何條件在本環境真正通過，證據不足以支持 PASS），但 backlog 仍為 Deployed。現依 §4.2 C.3 標 Redo（commit f4d690b0f），需 lead 重新派工。
**Scope:** backlog SA-096 Deployed→Redo（已 commit）；lead 回覆 `Received` 並以新 swe 分支重新派工 SA-096。
**Acceptance Criteria:** lead 回覆 `Received` 並開新 swe 重新派工；新 swe 依 REQ-076-statusline.md 實作/補驗，在具備 UI 狀態列與模型會話 stdin 的環境（互動 CLI）完成黑箱狀態列驗證，達成 AC-076-01～06。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md line 140
**Steps:**
1. Bash：確認 backlog SA-096 已為 Redo（`grep -n "^| SA-096 |" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`），貼真實輸出。
2. lead 以 herdr 回覆 `Received`（含 Task ID 與狀態），不得 prompt 自己。
3. lead 以新 swe 分支重新派工 SA-096，派工單寫明依 REQ-076-statusline.md 實作，swe 完工開 PR 一律 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096`（推分支、開 task PR、寫 PR 紀錄；不再手寫合併單、不直接執行 gh）。
**Notes:** 不載入任何 skill（專案 skill oh-my-moda-workflow 例外，查流程規則時可讀）；只改自己改的檔；不用 herdr 直接給 wD:p12（guard 擋）；本單僅通知 lead，不送 coordinator（per handoff.md A.8）。

## Reply

**Received:** （待 lead 回覆）backlog SA-096 已由 Deployed 改為 Redo（commit f4d690b0f），docs/acceptance/SA-096.md ACCEPTANCE FAIL（6 條 AC 全 ⏭ SKIP）。請 lead 以新 swe 分支重新派工 SA-096，swe 完工開 PR 一律 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096`。
