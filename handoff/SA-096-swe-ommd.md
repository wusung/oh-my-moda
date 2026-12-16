*** Begin File ***
**Task ID:** SA-096-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-095（REQ-075 output style）試跑閒置超過 10 分鐘，ommd 僅讀取程式碼與規劃，未產出任何程式碼改動（git log main..HEAD 無輸出、status 無變更），試跑無結論。接續派下一個 Pending 任務 SA-096（REQ-076 Status line）給 swe-ommd 試跑驗證。
**Scope:** ommd status line 功能：`statusLine` 設定（type=command、command、padding、refreshInterval、hideVimModeIndicator）、使用者級與專案級 settings 生效、JSON 經 stdin 傳入會話狀態、stdout 原樣渲染於專屬列、`/statusline <描述>` 產生腳本並寫入設定、`/statusline delete|clear|remove` 移除、執行逾時終止並保留上次輸出、COLUMNS/LINES 注入、輸出消毒（僅允許 ANSI SGR 與 OSC 8）。
**REQ:** docs/requirements/sa/REQ-076-statusline.md（FR-076-01~07、NFR-076-01~04、AC-076-01~06）
**Acceptance Criteria:** AC-076-01~06（見 REQ-076）：設定 statusLine.command 為 echo "[test]" 後狀態列顯示 [test]；腳本 cat stdin 驗證 JSON 含 model.display_name、context_window.used_percentage、workspace.current_dir、session_id、version；refreshInterval:1 每秒至少執行一次且 300ms 內合併；sleep 30 時 T+5s 仍顯示上次輸出且 UI 不卡頓；惡意控制序列被過濾；/statusline delete 後 statusLine 欄位消失。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-096-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-096-swe-ommd.md
*** End File *
