*** Begin File ***
**Task ID:** SA-105-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-104（背景會話管理子命令 agents/attach/logs/stop/rm/respawn）試跑閒置超過 10 分鐘：ommd pane 顯示 [SA-104-swe-ommd] > 等待輸入，探索代碼結構（session.rs SessionManager、agents/attach/kill/respawn、測試目錄）後未產出任何程式碼變更（git status 乾淨，git log main..HEAD 無輸出，未 commit），試跑無結論。deployed.json hash＝session bin＝78bf1e5c，版本一致、無新版本。依閒置處理，沒有新版本，派下一個 Pending 任務 SA-105（自我更新 update/upgrade）給 swe-ommd 試跑驗證。
**Scope:** ommd `update\|upgrade` 指令：檢查並安裝最新版；套件管理器安裝則改由套件管理器更新；`update` 檢查是否有可用的更新；`upgrade` 安裝最新版本的 Claude Code；當透過套件管理器安裝時，將更新過程委派給相應的套件管理器；在 Claude 回應進行中佇列執行（與其他指令相同的 queue 語義：Claude 回應完畢後執行）；更新過程必須顯示進度資訊；更新失敗時必須提供明確錯誤訊息；更新程式不應修改或刪除使用者的自訂設定和資料，除非明確獲得使用者同意；設定檔層級（REQ-011）儲存安裝後的設定；依賴診斷工具（REQ-065-doctor-command，用於檢查更新前後的系統狀態）。
**REQ:** docs/requirements/sa/REQ-105-update-command.md（FR-105-01~04、NFR-105-01~03、AC-105-01~04）
**Acceptance Criteria:** AC-105-01~04（見 REQ-105）：執行 `claude update` 時，若有可用更新，系統應成功下載並安裝最新版本；執行 `claude upgrade` 時，系統應成功安裝最新版本的 Claude Code；在 Claude 回應進行中輸入 `update` 或 `upgrade` → 於回合結束後執行，更新過程開始；當透過套件管理器安裝時，執行 `claude update` 應委派給套件管理器進行更新處理。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-105-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-105-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-105-swe-ommd.md
*** End File *
