**Task ID:** SA-090
**PR:** #220 https://github.com/wusung/oh-my-moda/pull/220
**分支：** SA-090-swe-20261511
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511
**Head：** bdf2bf0eea433b4d658f62876083852b46994f0d
**標題：** SA-090 Setup token command
**開立：** task_pr.py 2026-12-16 20:49:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-090
**From:** 推進器（巡檢 swe=2/3，backlog Pending=180，派發 swe-20261511 最高優先 Pending 需寫 code 項目）
**To:** swe-20261511 (pane wD:p1DR, tab wD:t1C8)
**Background:** backlog Pending=180，swe 有空位，派 SA-090（Setup token command）最高優先 Pending 需寫 code 項目實作。
**Assignee:** swe-20261511
**Scope:** 實作 REQ-079-setup-token-command.md：`setup-token` 子命令（設定長效認證 token，供 CI／腳本／headless 主機使用，需 Claude 訂閱）。逐項驗收 REQ-079 驗收條件（AC-079-01 ~ AC-079-04）。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511/oh-my-moda
**Acceptance Criteria:** 參考 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-079-setup-token-command.md 逐項驗收。

**Steps (依 skill reference/handoff.md §4.1 A.2：tool＋絕對路徑＋動作＋證據):**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511/docs/notes/swe/SA-090.md（有就讀：之前被退回時 swe 自己寫的筆記，不要重犯）；無則跳過。
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-079-setup-token-command.md，抄下驗收條件清單（AC-079-01 ~ AC-079-04）。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511/oh-my-moda 依 REQ-079 實作 setup-token 子命令（用 Edit／Write 工具改絕對路徑下的程式碼）。
4. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511/oh-my-moda && cargo check --workspace --tests（貼最後的結果行；有失敗先修到通過）。
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511/oh-my-moda && cargo test --workspace --no-fail-fast（貼最後的 test result 行；有失敗先修到通過；CI 仍為最終判定，使用者 2026-12-14）。
6. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511/docs/notes/swe/SA-090.md 寫筆記（使用者 2026-12-13：「學生自己寫，在看結果的時候寫筆記」）：Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511/docs/notes/swe/SA-090.md（有就讀），再用 Edit／Write 在檔尾加一節 `## 2026-12-16 swe-20261511`：**結果**、**根因**、**教訓**，各寫 1～3 行、只寫事實，不寫「已修正」之類的自評。
7. git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511 add <自己改的檔案…> docs/notes/swe/SA-090.md；git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261511 commit -m "SA-090: <修正說明>" -- <檔案…> docs/notes/swe/SA-090.md（訊息必含 Task ID；筆記與修正同一個 commit）。
8. python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-090 --title "SA-090 Setup token command" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支 SA-090-swe-20261511、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-merge-platform.md；不直接執行 gh、不 prompt platform）。

**範圍規則：** 只修本任務的問題；不寫測試報告／QA、不合併、不移除 worktree（推進器開 review tab 審查，merge-guard、CI、review 都通過由 pr-merge.sh 以 gh pr merge 合入 main，release.sh 再出版；衝突或退回時推進器會通知 swe 在原分支處理）。

**Notes:** 不要載入任何技能（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；改 repo 內任何檔案用 Claude Code 的 Edit／Write 工具（新檔 Write、改既有檔先 Read 再 Edit，old_string 從 Read 輸出逐字複製；交接單在主 tree /home/ubuntu/Workspace/oh-my-moda/handoff/，程式碼一律用自己 worktree 的絕對路徑）。

**已合入：** PR #220 6f7d42dd3f43ecd3de327ee844e977ecb24666bd（pr_merge.py）
