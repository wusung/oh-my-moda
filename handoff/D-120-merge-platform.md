**Task ID:** D-120
**PR:** #1131 https://github.com/wusung/oh-my-moda/pull/1131
**分支：** D-120-swe-20262799
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-120-swe-20262799
**Head：** 385d091203454dec0322ba29636be8628804ffc7
**標題：** D-120: 背景行程常駐並等待核准（REQ-036 FR-036-11～20）
**開立：** task_pr.py 2027-01-01 01:02:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-120 實作：背景工作階段常駐並可等待使用者核准（REQ-036 FR-036-11～20、AC-036-13～25）。

變更：
- 新增 `crates/oh-my-moda-cli/src/commands/background/ipc.rs`：Unix Domain Socket IPC 協議（IpcMsg）、伺服器 IpcServer（監聽 .sock 端點，0600 權限，廣播訊息給所有客戶端）、客戶端 IpcClient（連線、送 prompt、處理核准 y/n）。BgIpc 實作 oh_my_moda_agent::loop_::BackgroundIpc trait。
- `crates/oh-my-moda-cli/src/commands/background/store.rs`：BackgroundSessionRecord 新增 ipc_path 欄位；is_waiting_input() 輔助。
- `crates/oh-my-moda-cli/src/commands/background/attach.rs`：attach 連到背景行程的 IPC 端點（同一個行程，不另開 --resume，FR-036-14），顯示舊日誌後進入互動迴圈；沒有終端機時結束碼 1。
- `crates/oh-my-moda-cli/src/commands/background/mod.rs`：登記 ipc 模組。
- `crates/oh-my-moda-cli/src/commands/default.rs`：background_run（--bg 無 prompt 常駐模式），循環讀取 prompt 運行 agent，回合結束回 idle（FR-036-11、25）。
- `crates/oh-my-moda-agent/src/agent.rs`：Agent 新增 bg_ipc 欄位，傳遞到 AgenticLoop。
- `crates/oh-my-moda-agent/src/agent/loop_setup.rs`：new_loop 將 agent.bg_ipc 複製到 loop_.bg_ipc。
- `crates/oh-my-moda-agent/src/loop_.rs`：AgenticLoop 新增 bg_ipc 欄位；定義 BackgroundIpc trait。
- `crates/oh-my-moda-agent/src/loop_/prompt_answer.rs`：非 TTY 背景行程時透過 IPC 等待核准而非自動拒絕（FR-036-12）。
- `docs/notes/swe/D-120.md`：新增做法筆記。

狀態值（FR-036-13）：running、waiting (permission prompt)、idle、stopped、exited。

驗證：
- cargo check -p oh-my-moda-cli --tests 通過
- module_lint OK

行為變更（須寫進 changelog，見交付單 Notes）：
- --bg 工作階段回合結束後不結束，常駐等待輸入。
- 需要核准的工具在背景中不再直接拒絕，而是等待 attach 核准。
- 工作階段輸出不再印到呼叫端 stdout；用 ommd logs 或 ommd attach 查看。

TASKPR OPEN

**暫緩合併：** 接回功能無法運作，且既有的 attach 續接退步；需重新設計（lead 2027-01-01，見 D-120-swe-20262799.md 最後一節）
