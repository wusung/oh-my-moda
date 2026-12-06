**Task ID:** SA-205
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-101 Device code flow authentication（在無瀏覽器或輸入受限環境中提供驗證機制，使得 ommd 能夠在伺服器、容器或其他受限終端機上完成身份驗證流程）
**Acceptance Criteria:** 參考 REQ-101 檔案內容（docs/requirements/sa/REQ-101-device-code-flow.md）逐項驗收。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda/docs/requirements/sa/REQ-101-device-code-flow.md
2. Edit 檔案：依 REQ-101 實作功能（主要涉及 agent.rs、loop_.rs、hook.rs、main.rs 等）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-205:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。
