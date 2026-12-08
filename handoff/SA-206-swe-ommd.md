**Task ID:** SA-206
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-107-vscode-insiders.md：為 ommd 添加 --vscode-insiders 選項以提供內建的 VS Code 程式碼編輯功能
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd/oh-my-moda
**Acceptance Criteria:** 參考 REQ-107 檔案內容逐項驗收（AC-107-01 至 AC-107-06）：
- 給定 `--vscode-insiders` 選項，使用系統應該能夠正確識別並啟用內建程式碼編輯功能
- 給定一個程式碼檔案，使用內建編輯器應該能夠正確顯示程式碼內容
- 給定支援的程式語言，使用內建編輯器應該能夠提供語法高亮顯示
- 給定程式碼內容，使用內建編輯器應該能夠提供自動完成建議
- 給定程式碼檔案，使用內建編輯器應該能夠支援基本導航功能
- 給定啟用的內建編輯器，使用 AI 指令應該能夠無縫操作程式碼編輯功能
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-107-vscode-insiders.md
2. Edit 檔案：依 REQ-107 實作功能（主要涉及終端機佈局和視覺呈現相關程式碼）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-206:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。