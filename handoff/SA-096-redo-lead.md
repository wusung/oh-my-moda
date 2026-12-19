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

**Step 1：** 已確認 backlog SA-096 狀態為 Redo（line 140，`grep -n "^| SA-096 |" ...` 輸出：`| SA-096 | sa | Status line | Redo | Medium | lead (flow line) | ...`）。
**Step 2：** **Received：** SA-096-redo（Task ID SA-096，狀態 Redo，Medium，lead flow line；backlog line 140 已標 Redo）。
**Step 3：** 暫阻。swe 已達上限 4/4（swe-20261854 working、swe-20261856 working、swe-20261858 working、swe-20261860 working；swe-20261855 done 閒置），無法建立新 herdr tab（herdr tab create 被 hook 攔截：swe 已達上限 4/4）。既有 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-redo-swe-20261848（分支 SA-096-redo-swe-20261848，HEAD 24d2a1552）已建立待用。等待推進器關 tab（swe-20261855 done 可關，或任一 working 完工）後，以該 worktree 建立新 tab（label swe-202618xx）並派工 SA-096（swe 完工開 PR 一律 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096`）。

注意：backlog line 140 內文註記「PR #348 已合入 main，報告 docs/test-reports/SA-096.md；標 Deployed」與事實不符（docs/test-reports/SA-096.md 不存在，無 SA-096-redo tab/agent），以狀態欄 Redo 為準，本單仍需派工完成；內文註記需由 PM/lead 更正為與狀態欄一致。

**PR #400 作廢：** branch SA-096-redo-swe-20261848 因 merge-guard FAIL（131 分，crates/ 無改動），且分支命名 <ID>-redo-swe-N 會導致 task_pr／推進器將 Task ID 解析為 SA-096-redo，與 backlog 的 SA-096 不符、產生 ORPHAN。依 coordinator 指示，改用 <TaskID>-swe-N 命名（從 main 重開）。等待 swe 名額釋放後，重新建立 worktree／tab（label SA-096-swe-202618xx）並派工 SA-096（swe 完工開 PR 一律 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-096）。
