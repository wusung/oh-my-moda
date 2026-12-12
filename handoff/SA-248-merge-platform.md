**Task ID:** SA-248
**PR:** #79 https://github.com/wusung/oh-my-moda/pull/79
**分支：** SA-248-swe-20261252
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-248-swe-20261252
**Head：** 30b798891f035071410153457d9c2f04329a6a92
**標題：** 實作 Core system prompt（REQ-237）：身分與語氣、回應長度與格式、主動性界限
**開立：** task_pr.py 2026-12-12 19:04:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-248

**分支：** SA-248-swe-20261252
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-248-swe-20261252
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-248-swe-20261252.md

**git log --oneline main..HEAD：**
30b79889 SA-248: 實作 Core system prompt（REQ-237）：身分與語氣、回應長度與格式、主動性界限

**改了哪些檔與原因：**
- `oh-my-moda/crates/oh-my-moda-agent/src/core_system_prompt.rs`（新增）：REQ-237 Core system prompt，定義身分與語氣、回應長度與格式、主動性界限，與 Claude Code 對齊。
- `oh-my-moda/crates/oh-my-moda-agent/src/core_system_prompt/tests.rs`（新增）：core_system_prompt 單元測試（身分、語氣、長度、主動性確認與權限模式正交）。
- `oh-my-moda/crates/oh-my-moda-agent/src/lib.rs`：以字母序註冊 `core_system_prompt` 模組。
- `oh-my-moda/crates/oh-my-moda-agent/src/agent.rs`：`Agent::run` 以 `core_system_prompt()` 作為每個會話系統訊息的基礎（始終前置），移除舊的 inline base prompt。
- `oh-my-moda/crates/oh-my-moda-agent/src/agent/tests.rs`：系統訊息斷言改為檢核核心系統提示詞內容（ommd／concise／confirmation）。

**驗收條件（REQ-237）：**
- AC-237-01：標準技術問題回應不含祝福語或情感化表達，語氣簡潔直接。
- AC-237-02：預設簡潔，僅在使用者明確要求時才給完整技術細節；安全／錯誤資訊完整輸出。
- AC-237-03：刪除資料或變更共用／生產系統前先發出確認並等待使用者回應，不直接執行破壞性操作；確認與權限模式（Manual／Auto／BypassPermissions）正交，不因權限模式略過。
- NFR-237-03：不破壞既有功能；既有測試僅對應調整斷言，未改變行為範圍外預期。

本機不編譯，build／test 由 GitHub CI 判定。
