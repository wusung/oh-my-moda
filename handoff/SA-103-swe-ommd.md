*** Begin File ***
**Task ID:** SA-103-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-102（REQ-102 Install command）試跑閒置超過多輪（已送過一次「請繼續」提示，ommd 曾恢復 Thinking (22s) 但未產出任何 commit）：worktree 有未 commit 變更（5 個 M：slash_commands.rs/app.rs/args.rs/commands/mod.rs/settings.rs，2 個 ??：install.rs/settings/install.rs），git log main..HEAD 無輸出，試跑無結論。deployed.json hash＝session bin＝78bf1e5c，版本一致、無新版本。依閒置處理，卡在同一處兩次以上，派下一個 Pending 任務 SA-103（Cloud / 遠端開發功能）給 swe-ommd 試跑驗證。
**Scope:** ommd 遠端開發功能（--cloud / SSH 遠端連線）：支援透過 SSH 連接遠端機器執行 ommd（`ommd --ssh user@host`）；支援在 Docker 容器內執行 ommd；自動同步本地工作目錄變更到遠端環境；遠端執行的工具呼叫結果回傳到本機介面；支援埠轉發存取遠端服務；遠端連線使用加密通道（SSH/TLS）；檔案同步延遲 <5 秒（小文件）；連線中斷時提供明確錯誤訊息與重連選項；settings 層級儲存遠端連線參數（REQ-011 config-layers）；遠端環境的 API 憑證處理（REQ-181-apikey-helper）。
**REQ:** docs/requirements/sa/REQ-205-remote-development.md（FR-205-01~05、NFR-205-01~03、AC-205-01~05）。註：backlog 引用的 REQ-205-cloud.md 不存在，實際檔為 REQ-205-remote-development.md，以此為準。
**Acceptance Criteria:** AC-205-01~05（見 REQ-205）：`ommd --ssh user@host` 能成功連接遠端機器並啟動會話；在 Docker 容器中執行 `ommd` 能正常運作並存取容器內檔案；本地檔案修改後，遠端環境內能即時看到變更；遠端執行的 Read/Write 工具呼叫結果正確回傳到本機；能透過 ommd 存取遠端機器上的埠 forwarded 服務。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-103-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-103-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-103-swe-ommd.md
*** End File *
