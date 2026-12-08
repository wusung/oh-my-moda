**Task ID:** SA-201-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent that will work on SA-201-swe-ommd)
**Background:** Trial task assigned during idle handling of swe-ommd (previous task was idle for over 10 minutes). No new version available, so dispatched next trial task.
**Scope:** 實作 REQ-201-paste-collapse.md：大段貼上折疊（paste collapsing；REQ-201；CC 對齊）：互動輸入中 >800 字元或 >3 行貼上折疊為 `[Pasted text #N +M lines]`，提交時送出完整內容；bracketed paste（DECSET 2004）優先、無則啟發式（同批 stdin ≥2 換行）；佔位符為一般可編輯單元（整段刪除／與文字混排）；paste cache 0600/0700、隨 REQ-176 retention 清除、快取遺失時 shell/`/` 命令或空內容取消提交並保留原文；Enter 移除零寬字元；ommd 現況零 paste 處理。
**Acceptance Criteria:** 
- Follow the requirements in REQ-201-paste-collapse.md.
- Implement paste collapsing support and related logic.
- Ensure compatibility with existing ommd functionality.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-201-paste-collapse.md to understand the requirement.
2. Edit /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/main.rs or relevant files to add paste collapsing support.
3. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-201-swe-ommd:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform.
