*** Begin File ***
**Task ID:** SA-104-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-103（Cloud / 遠端開發功能，REQ-205-remote-development.md）試跑完成並 commit 97cdeb58（6 個檔案 +548）：新增 --ssh user@host[:port] CLI 旗標、SSH 遠端連線模組 ssh.rs（parse_ssh_target、ssh_connect_and_run 與 rsync 檔案同步、遠端啟動 ommd 與 stdout/stderr/stdin 轉發、ssh_port_forward 埠轉發、透過 system ssh 加密通道、明確錯誤訊息）、settings 層 remote.rs（RemoteSettings user/host/port/workdir/auto_sync/connect_timeout_secs、RemoteTarget::from_ssh_arg）；cargo check --workspace--tests 通過，cargo test -p oh-my-moda-config 149 passed，working tree clean。deployed.json hash＝session bin＝78bf1e5c，版本一致、無新版本。接續派下一個 Pending 任務 SA-104（背景會話管理子命令）給 swe-ommd 試跑驗證。
**Scope:** ommd 背景會話管理子命令 (agents/attach/logs/stop/rm/respawn)：`agents` 列出所有背景會話的 ID、名稱與狀態；`attach <id|name>` 附加至指定背景會話並恢復互動；`logs <id|name>` 顯示指定背景會話的日誌輸出；`stop|kill <id>` 停止指定背景會話並回傳確認訊息；`rm <id>` 移除指定背景會話並回傳確認訊息；`respawn [id]` 重新生成指定背景會話（若未指定 ID 則重新生成最後一個會話）。當指定的會話 ID 或名稱不存在時，提供明確錯誤訊息。背景會話必須適當隔離不同使用者的會話。依賴背景會話基礎設施、工作樹管理系統、進程管理系統。
**REQ:** docs/requirements/sa/REQ-104-background-session-commands.md（FR-104-01~06、NFR-104-01~03、AC-104-01~06）
**Acceptance Criteria:** AC-104-01~06（見 REQ-104）：`claude agents` 列出所有背景會話資訊（ID、名稱、狀態）；`claude attach <existing-session-id>` 附加至指定會話並恢復互動；`claude logs <session-id>` 顯示該會話的日誌輸出；`claude stop <session-id>` 停止指定會話並回傳確認訊息；`claude rm <session-id>` 移除指定會話並回傳確認訊息；`claude respawn` 或 `claude respawn <session-id>` 重新生成指定的背景會話。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-104-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-104-swe-ommd.md
*** End File *
