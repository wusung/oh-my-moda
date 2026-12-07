**Task ID:** SA-060
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-060-ultrareview.md：SA self-driven: study & implement per REQ-060-ultrareview.md
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd/oh-my-moda
**Acceptance Criteria:** 參考 REQ-060-ultrareview.md 內容逐項驗收
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-060-ultrareview.md
2. Edit 檔案：依 REQ-060 實作功能。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-060:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。
