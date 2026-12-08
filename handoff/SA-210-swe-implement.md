**Task ID:** SA-210-swe-implement
**From:** pm (wD:pW)
**To:** swe-N
**Assignee:** <specific swe-N to be assigned>
**Background:** The user has updated REQ-207-interactive-layout.md and adjusted SA-210 to backlog highest priority (Redo, High). We need to assign swe to implement REQ-207-interactive-layout.md as per SA-210.
**Scope:** 實作 REQ-207-interactive-layout.md：oh-my-moda 互動模式的終端機佈局與視覺呈現需與 Claude Code 對齊
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-implement/oh-my-moda (swe-N to create worktree as needed)
**Acceptance Criteria:** 參考 REQ-207 檔案內容逐項驗收（包括啟動歡迎畫面、對話區／輸入區／底部列的版面分區、工作中進度指示、以及建議清單行為必須與 Claude Code 完全對齊）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md
2. Edit 檔案：依 REQ-207 實作功能（主要涉及終端機佈局和視覺呈現相關程式碼）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-implement/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-210:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。