*** Begin File ***
**Task ID:** SA-092-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-081 (REQ-061 fork session) 試跑已完成（commit 54f05448，AC-061-01/02/03 全通過，cargo check --workspace--tests 通過，工作區乾淨）。接續派下一個 Pending 任務 SA-092（REQ-072 update/upgrade 命令）給 swe-ommd 試跑驗證。
**Scope:** ommd update/upgrade 自我更新命令：查詢最新版本、與目前版本比較、原生安裝原子替換＋SHA-256 驗證、套件管理器安裝導引套件管理器、已是最新則輸出訊息並退碼 0、更新失敗不留損毀安裝。
**REQ:** docs/requirements/sa/REQ-072-update-command.md（FR-072-01~05、NFR-072-01~03、AC-072-01~05）
**Acceptance Criteria:** AC-072-01~05（見 REQ-072）：新版可用時 ommd --version 反映新版且舊版 .prev 備份可取得；已是最新輸出已是最新並退碼 0 檔案未修改；套件管理器標記存在時不下載不修改並輸出套件管理器更新指令；校驗和不符時非零退碼且現行 ommd 仍可執行；斷網逾時後非零退碼並輸出明確錯誤，現行安裝完好。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-092-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-092-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-092-swe-ommd.md
*** End File ***
