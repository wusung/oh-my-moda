*** Begin File ***
**Task ID:** SA-110-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-107（自動壓縮視窗 /autocompact）試跑完成並 commit c2540982（實作 /autocompact 自動上下文壓縮），cargo check 通過，cargo test 編譯超時未在本機完成，CI 為最終判定。deployed.json hash＝session bin＝78bf1e5c，版本一致、無新版本。依閒置處理，無新版本，派下一個 Pending 任務 SA-110（Goal /goal 完成條件迴圈）給 swe-ommd 試跑驗證。
**Scope:** ommd `/goal <condition>` 指令：設定完成條件，每個回合結束由小型快速模型評估條件是否滿足（Not yet met / Met / Impossible 三態）；Met → 清除 goal 並記錄 achieved；Impossible → 清除並記錄 failed＋理由；`/goal` 無參數顯示條件／時長／回合數／token／最近理由；`/goal clear` 清除（別名 stop/off/reset/none/cancel）；背景工作中不評估；卡死保護（連續多回合無 tool use → 停止迴圈、印警告）；錯誤分類（未可修復錯誤 → 清除 goal 並印 Goal cleared after an unrecoverable error）；`--resume`/`--continue`/picker 恢復時還原未完成 goal；`-p` 模式可用；`disableAllHooks` 或 allowManagedHooksOnly 時 `/goal` 不可用；`OMMD_DEFAULT_HAIKU_MODEL` 可覆寫評估模型；`CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0` 停用 check-in 與自動重試。依賴 REQ-030 hooks、REQ-033 permission-modes、REQ-038 resume、REQ-004 hooks。M2。
**REQ:** docs/requirements/sa/REQ-091-goal.md（FR-091-01~14、NFR-091-01~04、AC-091-01~09）
**Acceptance Criteria:** AC-091-01~09（見 REQ-091）：`/goal all tests in test/auth pass` → 立即開始回合；條件達成後 transcript 出現 achieved 記錄、狀態列 goal 消失；條件為不可能事 → 評估器回 Impossible，goal 被清除並記錄 failed＋理由；`/goal`（無參數）顯示條件、時長、回合數、token、最近理由；`/goal clear` 後再執行顯示 `No goal set`；模擬 evaluator 連續回 Not-yet-met 且 Claude 無 tool use 多回合 → 系統停止迴圈並印警告，goal 仍 active；背景 subagent 執行 >30 分鐘 → 收到 check-in（列出運行中任務）；主動 check-in 第 4 次不再觸發；`--resume` 恢復含 active goal 的 session → goal 仍 active、計時歸零；達成後 transcript 記錄 achieved；`disableAllHooks: true` → `/goal` 回報不可用且不送任何評估請求；`CLAUDE_CODE_GOAL_CHECKIN_MINUTES=0` → 無 check-in、無自動重試；auth 失敗（自管憑證情境）→ goal 自動清除且訊息含 `Goal cleared after an unrecoverable error`。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-110-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-110-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-110-swe-ommd.md
*** End File ***
