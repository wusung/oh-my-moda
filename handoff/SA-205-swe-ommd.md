**Task ID:** SA-205
**From:** monitor → **To:** swe-ommd (pane wD:pDM)
**Background:** 試跑任務，由 OMMD-WATCH 依閒置處理步驟 3 派發。
**Assignee:** swe-ommd (pane wD:pDM)
**Scope:** 實作 REQ-101-device-code-flow.md：為 ommd 添加 --device-code-flow 選項以提供設備碼流程驗證功能
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda
**Acceptance Criteria:** 參考 REQ-101 檔案內容逐項驗收（AC-101-01 至 AC-101-05）：
- 給定 `--device-code-flow` 選項，使用系統應該能夠正確識別並啟用 device code flow 驗證模式
- 給定啟動的 device code flow 流程，系統應該能夠顯示有效的驗證網址和一次性驗證碼
- 給定使用者已在別處完成驗證，系統應該能夠檢測到驗證狀態變更並完成驗證流程
- 給定驗證成功完成，系統應該能夠安全地儲存取得的認證憑證以供後續使用
- 給定適當的逾時機制，系統應該能夠避免無限等待驗證完成
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-101-device-code-flow.md
2. Edit 檔案：依 REQ-101 實作功能（主要涉及命令列選項處理和驗證流程實作）。
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-205-swe-ommd/oh-my-moda && cargo check --workspace
4. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `SA-205:` 開頭。
5. 重複步驟 1-4，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。僅做到個人滿意或卡住時停止，由監控者繼續觀察。