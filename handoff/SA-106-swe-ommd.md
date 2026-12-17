*** Begin File ***
**Task ID:** SA-106-swe-ommd
**From:** OMMD-WATCH (coordinator)
**To:** swe-ommd tab (wD:pDM, pane wD:pDM)
**Assignee:** swe-ommd agent
**Background:** SA-105（自我更新 update/upgrade）試跑完成並 commit b5cf4c5d 到分支 SA-105-swe-ommd（6 檔 +435/-1），cargo check 通過，SA-105 新測試 3 項皆通過。deployed.json hash＝session bin＝78bf1e5c，版本一致、無新版本。依閒置處理，沒有新版本，派下一個 Pending 任務 SA-106（雲端排程任務 /schedule）給 swe-ommd 試跑驗證。
**Scope:** ommd `/schedule` 指令：雲端排程任務（別名 /routines）、Schedule/API/GitHub 三觸發器、cron ≥ 1h、one-off 自動關閉、`/schedule list|update|run`、每小時 100 次執上限、Enterprise 需 Remote sessions 開關；依賴 雲端基礎設施和服務、認證和授權系統、任務隊列和執行引擎；M3 - 這是一個進階功能，建議在核心功能穩定後實作。
**REQ:** docs/requirements/sa/REQ-106-schedule-cloud-tasks.md（FR-106-01~07、NFR-106-01~03、AC-106-01~05）
**Acceptance Criteria:** AC-106-01~05（見 REQ-106）：執行 `claude schedule` 時，系統應進入對話模式以建立新的排程任務；執行 `claude schedule list` 時，系統應列出所有已定義的排程任務；執行 `claude schedule run <task-id>` 時，系統應執行指定的排程任務；執行一次性排程任務後，該任務應自動從列表中移除；單個工作區內的排程任務在任何一小時內的執行次數不應超過 100 次。
**試跑規則：** 做到哪算哪；只改本 worktree（/home/ubuntu/Workspace/oh-my-moda-wt/SA-106-swe-ommd/oh-my-moda）；cargo check；commit 到自己的分支 SA-106-swe-ommd；不寫合併單、不改 backlog/changelog、不通知 platform；不寫 handoff 至 worktree 內（handoff 檔放倉庫根目錄 handoff/）。
**Artifact Location:** handoff/SA-106-swe-ommd.md
*** End File ***
