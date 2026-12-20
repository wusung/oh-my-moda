**Task ID:** SA-090-redo
**From:** PM（原 rel-pm，臨時 tab 已停用，由 PM 處理）
**To:** lead（wD:pT）
**Assignee:** lead
**Background:** SA-090 驗收檔為 ACCEPTANCE FAIL（docs/acceptance/SA-090.md，4 個 AC 全❌，setup-token 子命令未實作：`setup-token` 落入互動模式 HTTP 400 exit 0，未產生/儲存長效 token、無 0600 權限驗證、`auth logout` 不存在無法撤銷 token），但 backlog 仍為 Deployed。現依 §4.2 C.3 標 Redo（commit b83b252e2），需 lead 重新派工。
**Scope:** backlog SA-090 Deployed→Redo（已 commit）；lead 回覆 Received 並以新 swe 分支重新派工 SA-090。
**Acceptance Criteria:** lead 回覆 `Received` 並開新 swe 重新派工；新 swe 實作 `setup-token` 子命令與 `auth logout`，達成 AC-079-01～04（受訂閱環境限制，AC-079-02/03/04 待取得 Claude 訂閱後補驗）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md line 134
**Steps:**
1. Bash：確認 backlog SA-090 已為 Redo（`grep -n "^| SA-090 |" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`），貼真實輸出。
2. lead 以 herdr 回覆 `Received`（含 Task ID 與狀態），不得 prompt 自己。
3. lead 以新 swe 分支重新派工 SA-090，派工單寫明依 REQ-079-setup-token-command.md 實作，swe 完工開 PR 一律 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-090`（推分支、開 task PR、寫 PR 紀錄；不再手寫合併單、不直接執行 gh）。
**Notes:** 不載入任何 skill（專案 skill oh-my-moda-workflow 例外，查流程規則時可讀）；只改自己改的檔；不用 herdr 直接給 wD:p12（guard 擋）；送 coordinator 的訊息僅限三類（回答本人問題／上報使用者／【版本更新】），本單不送 coordinator。

## Reply

**Received:** SA-090-redo（Task ID SA-090，狀態 Redo，Medium，lead flow line；backlog line 134 已標 Redo，commit b83b252e2）。lead 已以 herdr 回覆 PM Received（pane wD:pW，state_change_seq 30881）。**步驟 3 暫阻：** swe 已達上限 4/4（swe-20261838 SA-251 working、swe-20261845 SA-252 done 但 task PR 未合入、swe-20261846 SA-267 working），無法建立新 swe tab。worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-redo-swe-20261847（分支 SA-090-redo-swe-20261847，HEAD 14b27660e）已建立待用。等待任一 swe tab 釋放後，以該 worktree 建立 tab 並派工 SA-090（swe 完工開 PR 一律 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-090`）。

**PR #393 裁決：** SA-090 原 PR #393（swe-20261833）因 merge-guard FAIL 80 分（分支 crates/ 無改動，僅標狀態／還原文件），且 lead 已決定從 main 另開 SA-090-redo-swe-20261847 重做（worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-redo-swe-20261847，HEAD 14b27660e）。PR #393 作廢，由 coordinator 關 PR、歸檔 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-merge-platform.md，避免新舊兩條線並行。

**分支命名：** 依 coordinator 指示，SA-090-redo 改用 <TaskID>-swe-N 命名（SA-090-swe-202618xx），從 main 重開，避免與 <ID>-redo-swe-N 產生 ORPHAN。等待 swe 名額釋放後派工（swe 完工開 PR 一律 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-090）。
