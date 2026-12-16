*** Begin File ***
**Task ID:** SA-099-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-098（REQ-078 Keybindings）試跑閒置超過 10 分鐘，ommd 僅閱讀需求與程式碼結構，未產出任何程式碼變更（git status 乾淨，git log main..HEAD 無輸出），試跑無結論。接續派下一個 Pending 任務 SA-099（REQ-080 Context command）給 swe-ommd 試跑驗證。
**Scope:** ommd context 指令功能：`/context [all]` 以彩色網格視覺化 context window 使用情況；顯示各類佔用（system prompt/tools、memory/AGENTS.md、對話歷史、其他）比例；容量警示（超過 80% 警告、超過 100% 顯示超出量與釋放空間指令建議如 /compact）；列出 top 佔用項目與最佳化建議；`/context all` 展開逐項明細（每個工具/檔案/訊息類別的 token 佔用）；顯示目前模型 context window 大小與剩餘 token 數；終端寬度不足時降級為列表；計算不得發起 API 請求（僅本地 token 計數/估算），執行時間 < 200ms。
**REQ:** docs/requirements/sa/REQ-080-context-command.md（FR-080-01~05、NFR-080-01~03、AC-080-01~05）
**Acceptance Criteria:** AC-080-01~05（見 REQ-080）：執行 `/context` 顯示含各類別百分比的網格，總和與「目前已用/上限」一致（誤差 <5%）；大量工具輸出會話列出消耗最高的工具，建議區含可執行動作（如 `/compact`）；模擬超限時輸出包含超出量與釋放空間指令建議；`/context all` 輸出條目數多於預設模式且每個條目附 token 數；終端寬度 60 欄時輸出降級為列表且不斷行錯亂。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-099-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-099-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-099-swe-ommd.md
*** End File *
