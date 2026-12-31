**Task ID:** SA-346
**PR:** #1058 https://github.com/wusung/oh-my-moda/pull/1058
**分支：** SA-346-swe-20262717
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262717
**Head：** 7c62af3a0420020b9803bfa01bd78f583247574c
**標題：** SA-346 PermissionRequest hook 決策與權限詢問整合（第 3 批）
**開立：** task_pr.py 2026-12-31 08:52:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-346
**分支：** SA-346-swe-20262717
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262717/oh-my-moda
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-swe-20262717.md

**git log --oneline main..HEAD：**
7c62af3a0 SA-346: PermissionRequest hook 接上權限詢問流程、第 2 個 commit（測試 1～19、文件）
4d5122e52 SA-346: d201_ 期望清單加入 PermissionRequest
bdc535dea SA-346: 修正 cancel-token-other-unaffected 測試時序
37e2a9183 SA-346: 縮短 stdin_gate terminal child 函式以通過 module_lint
dee41c4d0 SA-346: 整理 PermissionRequest judge，去除重複判定
527cf4933 SA-346: PermissionRequest 的 decision 改讀物件格式，補失敗原因與警告
6f95e1d88 SA-346: 用 tokio current-thread runtime 跑單元測試，避免 block_on panic
4fad6a7c4 SA-346: 修正 PermissionRequest 單元測試的判定邏輯
b315acfe1 SA-346: PermissionRequest hook 的執行與判定、單一詢問取消（第 1 批）

**改了哪些檔與原因：**

oh-my-moda/crates/oh-my-moda-hooks/src/hook/permission_request.rs（新）：
- PermissionRequest hook 執行與判定（REQ-309 FR-309-13/14/16）：以 FuturesUnordered 並行執行，deny 立即回傳，允許 updatedInput（物件格式 decision.behavior），systemMessage 最外層字串，onFailure: "block" 處理。

oh-my-moda/crates/oh-my-moda-hooks/src/hook/permission_request/tests.rs（新）：
- 24 個單元測試涵蓋 judge 表格每一列，deny 不等慢 hook，多個 updatedInput 取最後一個。

oh-my-moda/crates/oh-my-moda-agent/src/loop_/permission_request.rs（新）：
- asks_hook / ask_permission / ask_user / show_hook_outcome / may_approve：將 PreToolUse 詢問分支與 PermissionRequest hook 串接，先決定者生效；may_approve 純函式（AlwaysAsk/CriticalRemoval/always_ask 不可由 hook 核准）。

oh-my-moda/crates/oh-my-moda-agent/src/loop_/permission_request/tests.rs（新）：
- may_approve 單元測試涵蓋每個 ToolClass，不執行任何刪除命令。

oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_call.rs：
- Allow(updated_input) 分支：updated_input::apply → 重新計算 loss → HookGate 重新判定；命中 ask 規則或 may_approve 為假則由使用者回答，不再執行 hook。

oh-my-moda/crates/oh-my-moda-agent/src/loop_/max_turns.rs：
- stop_after_tool_error 新增 HookInterrupt 分支：interrupt 時補齊 tool_result，結束回合，-p 結束碼 1。

oh-my-moda/crates/oh-my-moda-agent/src/loop_/skill_call.rs：
- -p Prompt 分支加 !asks_hook 條件，避免 -p 中直接拒絕而繞過 hook。

oh-my-moda/crates/oh-my-moda-agent/src/loop_/terminal_prompt.rs：
- CANCEL task_local，兩個 spawn_blocking 內以 cancel::with_token 包住 ask_line/ask_menu。

oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_permission.rs：
- gate_sync 的 hook_interactive = answerable || asks_hook；ask_permission 維持原 answerable。

oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs：
- mod permission_request 字母序登記。

oh-my-moda/crates/oh-my-moda-cli/tests/it/sa346_permission_request.rs（新）：
- -p 測試 1～15：沒有 hook/deny/deny+interrupt/deny規則/dontAsk/permission-prompts none/PreToolUse ask/allow+updatedInput/deny規則重判/ask規則重判/各種非法輸出/allow+exit 1/2/onFailure block/allow+deny 兩順序/損毀設定檔/hook 輸入欄位/HTTP hook/safe-mode/bare/Skill 工具。

oh-my-moda/crates/oh-my-moda-cli/tests/it/sa346_permission_request_interactive.rs（新）：
- 互動測試 16～19：hook 延遲 allow/使用者先答是/hook 立即 deny/hook 無決策。

oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：
- 字母序登記 sa346_permission_request、sa346_permission_request_interactive。

oh-my-moda/crates/oh-my-moda-config/src/settings/hook_events.rs、tool_matcher.rs：
- "PermissionRequest" 從 UNSUPPORTED 移到 SUPPORTED，TOOL_EVENTS 加入。

oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate/cancel.rs（新）：
- CancelToken 實作單一詢問取消，與 task-local CANCEL 配合。

oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate/prompt.rs、tests/terminal.rs：
- Prompt 加 token 欄位；cancel-token-other-unaffected 測試時序修正。

oh-my-moda/crates/oh-my-moda-cli/tests/it/d201_hook_events.rs：
- 期望清單加入 "PermissionRequest"（lead 裁決確認，產品碼不變）。

文件：
- docs/usage.md（repo 根）：新增「PermissionRequest Hook」章節（v0.12.0 起，尚未出版），含觸發時機、決策欄位表、不可核准項目、多個 hook 規則、設定範例。
- docs/notes/swe/SA-346.md：檔尾追加第 2 批筆記。

**驗收條件：**
- module_lint：MODULE-LINT OK 1557
- cargo check -p oh-my-moda-agent / -p oh-my-moda-cli：QUICK PASS
- 測試（GitHub Actions quick_test.py）：待跑 sa346_、d201_、d196_、d217_、sa171_、--lib 五組全過
- decision 一律為物件格式 {"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"|"deny",...}}}

**純文件：** 否（含程式碼與測試）
**大量刪除：** 否

**暫緩合併：** lead 審查退回 7c62af3a0（module_lint FAIL、hook 沒有觸發、sa346_ 17 項失敗、取消機制無效）；lead 正在做修正檔，修正 commit 審查通過後由 lead 解除。
