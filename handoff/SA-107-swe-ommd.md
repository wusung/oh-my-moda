*** Begin File ***
**Task ID:** SA-107-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-106（雲端排程任務 /schedule）試跑閒置 ≥10 分鐘：ommd pane 停在規劃階段（7 步驟實作計畫），未建立任何檔案，git status 乾淨，git log main..HEAD 無輸出，未 commit，試跑無結果（成果不進系統）。deployed.json hash＝session bin＝78bf1e5c，版本一致、無新版本。依閒置處理，無新版本，派下一個 Pending 任務 SA-107（自動壓縮視窗 /autocompact）給 swe-ommd 試跑驗證。
**Scope:** ommd `/autocompact` 指令：自動觸發上下文壓縮當上下文窗口達到一定閾值時，無需手動干預；接受 `/autocompact <threshold>` 作為啟動參數；監控上下文窗口使用量；達到指定閾值時自動觸發上下文壓縮機制；不應該干擾 Claude Code 的正常處理和回應；依賴 上下文壓縮機制、上下文監控系統；M2 - 這是一個上下文管理功能，建議在基礎上下文功能穩定後添加。
**REQ:** docs/requirements/sa/REQ-107-autocompact.md（FR-107-01~04、NFR-107-01~03、AC-107-01~03）
**Acceptance Criteria:** AC-107-01~03（見 REQ-107）：執行 `claude --autocompact 500` 並發送足夠大的訊息觸發壓縮時，系統應該自動觸發上下文壓縮；執行 `claude --autocompact 1000` 與未指定 `--autocompact` 時，前者應該在較低的訊息量下觸發壓縮；自動壓縮過程不應該導致會話狀態丟失或功能異常。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-107-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-107-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-107-swe-ommd.md
*** End File ***
