# 任務交接單：SA-204（Internal tools default disabled）→ swe-ommd 試跑

**Task ID:** SA-204
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-204-builtin-tools-off.md：ommd 預設不註冊專用工具（Read/Write/Edit/Fs/Glob/Grep/WebFetch 等），僅留 bash 為核心的最小內建集；需要專用工具時以 --tools 參數開啟。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda
**Acceptance Criteria:** 參考 REQ-204 檔案內容逐項驗收。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-204-builtin-tools-off.md
2. Edit 檔案：依 REQ-204 實作功能（主要涉及相關程式碼）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-204:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。