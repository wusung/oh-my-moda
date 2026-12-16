*** Begin File ***
**Task ID:** SA-093-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-092 (REQ-072 update/upgrade 命令) 試跑閒置超過 10 分鐘，ommd 僅讀取原始碼探索，未改任何檔案、未產出 AC 對照結論（git log main..HEAD 無輸出、status 無變更）。接續派下一個 Pending 任務 SA-093（REQ-073 sandbox）給 swe-ommd 試跑驗證。
**Scope:** ommd sandbox 功能：sandbox.enabled 設定與 /sandbox 切換、寫入限制（工作目錄、每使用者暫存目錄、--add-dir）、網路限制（proxy + allowedDomains）、excludedCommands、failIfUnavailable、憑證遮罩、違反規則明確錯誤、子行程規則遞迴、停用後降級警告。
**REQ:** docs/requirements/sa/REQ-073-sandbox.md（FR-073-01~08、NFR-073-01~04、AC-073-01~07）
**Acceptance Criteria:** AC-073-01~07（見 REQ-073）：沙箱啟用後 touch $HOME/test-sandbox-escape 失敗且檔案不存在，工作目錄 touch 成功；curl 未列入網域失敗，加入 allowedDomains 後成功；遮罩憑證在 white list 網域代換成功，非白名單收到佔位符；failIfUnavailable 且沙箱無法建立時 shell 命令非零退出並輸出明確錯誤；excludedCommands 下 docker ps 不進沙箱；停用沙箱後行為相反且輸出含停用警告；子行程同樣被拒絕。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-093-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-093-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-093-swe-ommd.md
*** End File ***
