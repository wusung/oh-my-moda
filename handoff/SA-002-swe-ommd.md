**Task ID:** SA-002
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-002 權限模式（REQ-002-permission-mode.md）：研究並實作權限模式功能，包括自動核准和手動核准的行為，以及相關的提示訊息。
**Acceptance Criteria:** 參考 REQ-002 檔案內容（docs/requirements/sa/REQ-002-permission-mode.md）逐項驗收。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-002-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-002-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-002-permission-mode.md
2. Edit 檔案：依 REQ-002 實作功能（主要涉及 agent.rs、loop_.rs、hook.rs、main.rs 等）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-002-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-002:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。