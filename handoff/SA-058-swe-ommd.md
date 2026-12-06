**Task ID:** SA-058
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-058-no-chrome.md：--no-chrome 選項用於關閉 Claude Code 在 Chrome 模式下的運行，即不在 Chrome 瀏覽器中打開介面。
**Acceptance Criteria:** 參考 REQ-058 檔案內容逐項驗收。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-ommd/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-058-no-chrome.md
2. Edit 檔案：依 REQ-058 實作功能（主要涉及相關程式碼）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-058:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。