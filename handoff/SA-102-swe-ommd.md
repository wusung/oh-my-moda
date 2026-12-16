*** Begin File ***
**Task ID:** SA-102-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-101（REQ-082 Insights command）試跑閒置超過 2 輪（連續 6 分鐘）：ommd 已 cherry-pick SA-100 commit cd8ccf8b 並編輯 settings/context.rs 加入 cleanup_period_days（預設 30 天），但未開始創建 insights.rs 實作，亦未 commit（git status 僅顯示 1 個 M，git log main..HEAD 僅 cd8ccf8b cherry-pick），試跑無結論。deployed.json hash＝session bin＝78bf1e5c，版本一致、無新版本。依閒置處理，卡在同一處兩次以上，派下一個 Pending 任務 SA-102（REQ-102 Install command）給 swe-ommd 試跑驗證。
**Scope:** ommd `install [options] [target]` 指令：安裝或更新 Claude Code 原生建置；[target] 選擇版本（stable、latest 或特定版本號）；必須能下載並安裝指定版本的 Claude Code 原生建置；在 Claude 回應進行中佇列執行（與其他指令相同的 queue 語義：Claude 回應完畢後執行）；安裝過程必須顯示進度資訊；安裝失敗時必須提供明確錯誤訊息；設定檔層級（REQ-011）儲存安裝後的設定；依指令佇列語義（REQ-003）。
**REQ:** docs/requirements/sa/REQ-102-install-command.md（FR-102-01~03、NFR-102-01~02、AC-102-01~04）
**Acceptance Criteria:** AC-102-01~04（見 REQ-102）：`install latest` 成功下載並安裝最新版本；`install stable` 成功下載並安裝穩定版本；`install 1.2.3` 成功下載並安裝版本 1.2.3；在 Claude 回應進行中輸入 `install ...` → 於回合結束後執行，安裝過程開始。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-102-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-102-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-102-swe-ommd.md
*** End File *
