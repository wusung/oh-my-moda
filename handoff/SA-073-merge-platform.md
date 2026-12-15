**Task ID:** SA-073
**PR:** #164 https://github.com/wusung/oh-my-moda/pull/164
**分支：** SA-073-swe-20261401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401
**Head：** 28878790ae6705f66715a542fd420b0d1133fbaa
**標題：** SA-073 Max tokens
**開立：** task_pr.py 2026-12-15 11:28:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-073
**From:** 推進器（swe=1/2，派發 swe-20261401 最高優先 Pending 需寫 code 項目）
**To:** swe-20261401 (pane wD:p179, tab wD:t15S)
**Background:** backlog Pending=196，swe 有空位，派 SA-073（Max tokens）最高優先 Pending 需寫 code 項目實作。
**Assignee:** swe-20261401
**Scope:** 實作 REQ-015-max-tokens.md：`--max-tokens` 旗標（限制輸出最大 token 數）。逐項驗收 REQ-015 驗收條件。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401/oh-my-moda
**Acceptance Criteria:** 參考 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-015-max-tokens.md 逐項驗收。

**Steps (依 skill reference/handoff.md §4.1 A.2：tool＋絕對路徑＋動作＋證據):**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401/docs/notes/swe/SA-073.md（有就讀：之前被退回時 swe 自己寫的筆記，不要重犯）；無則跳過。
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-015-max-tokens.md，抄下驗收條件清單。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401/oh-my-moda 依 REQ-015 實作 `--max-tokens` 功能（用 Edit／Write 工具改絕對路徑下的程式碼）。
4. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401/oh-my-moda && cargo check --workspace --tests（貼最後的結果行；有失敗先修到通過）。
5. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401/oh-my-moda && cargo test --workspace --no-fail-fast（貼最後的 test result 行；有失敗先修到通過；CI 仍為最終判定，使用者 2026-12-14）。
6. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401/docs/notes/swe/SA-073.md 寫筆記（使用者 2026-12-13：「學生自己寫，在看結果的時候寫筆記」）：Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401/docs/notes/swe/SA-073.md（有就讀），再用 Edit／Write 在檔尾加一節 `## 2026-12-15 swe-20261401`：**結果**、**根因**、**教訓**，各寫 1～3 行、只寫事實，不寫「已修正」之類的自評。
7. git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401 add <自己改的檔案…> docs/notes/swe/SA-073.md；git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401 commit -m "SA-073: <修正說明>" -- <檔案…> docs/notes/swe/SA-073.md（訊息必含 Task ID；筆記與修正同一個 commit）。
8. python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-073 --title "SA-073 Max tokens" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-073-merge-platform.md；不直接執行 gh、不 prompt platform）。

**範圍規則：** 只修本任務的問題；不寫測試報告／QA、不合併、不移除 worktree（推進器開 review tab 審查，merge-guard、CI、review 都通過由 pr-merge.sh 以 gh pr merge 合入 main，release.sh 再出版；衝突或退回時推進器會通知 swe 在原分支處理）。

**Notes:** 不要載入任何技能（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；改 repo 內任何檔案用 Claude Code 的 Edit／Write 工具（新檔 Write、改既有檔先 Read 再 Edit，old_string 從 Read 輸出逐字複製；交接單在主 tree /home/ubuntu/Workspace/oh-my-moda/handoff/，程式碼一律用自己 worktree 的絕對路徑）。
