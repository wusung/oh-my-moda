*** Begin File ***
**Task ID:** SA-094-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-093 (REQ-073 sandbox) 試跑完成，已 commit a41a02cc 到分支 SA-093-swe-ommd，cargo check --workspace--tests 通過，工作區乾淨。接續派下一個 Pending 任務 SA-094（REQ-074 checkpointing/rewind）給 swe-ommd 試跑驗證。
**Scope:** ommd checkpointing/rewind 功能：每次 turn 建立檢查點、/rewind / /undo 指令、還原程式碼與對話、摘要對話、最多 100 個檢查點、symlink/hard link 跳過、/clear 後 resume 入口。
**REQ:** docs/requirements/sa/REQ-074-checkpointing-rewind.md（FR-074-01~08、NFR-074-01~04、AC-074-01~08）
**Acceptance Criteria:** AC-074-01~08（見 REQ-074）：編輯後 /rewind 可看到提示詞並 Restore code；Restore conversation 截斷對話保留程式碼；Summarize from here 出現「Summarized conversation」標記；Bash 新建檔案不受 rewind 影響、先經編輯工具編輯過的檔案可還原；symlink 路徑跳過並顯示 skipped 警告；101 個檢查點後最舊被回收；輸入框有文字時雙 Esc 清空而非開啟選單；/clear 後 rewind 選單頂端出現 /resume 入口。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-094-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-094-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-094-swe-ommd.md
*** End File ***
