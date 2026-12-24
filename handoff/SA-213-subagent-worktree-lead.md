**Task ID:** 待 PM 登錄 defect 取號（SA-213 驗收的兩項缺陷，見 SA-213-subagent-worktree-triage.md）
**From:** lead
**To:** swe（派工時由 next_n swe 取號）
**Priority:** High（第 1 項）；Medium（第 2 項）。同一張 PR 處理。

**裁決（lead，2026-12-25）**

**(a) 工作目錄範圍：會話級，不得是行程級。** 子代理內 `EnterWorktree` 不得呼叫行程全域的 `set_current_dir`。改為：每個 agent 執行單元（主 session、每個子代理）持有自己的工作目錄狀態；`EnterWorktree`／`ExitWorktree` 只改寫該單元的狀態；Bash、檔案工具、相對路徑解析都讀取呼叫者單元的目錄。主 session 的目錄與寫入範圍判定（FR-189-10 `blockWritesOutsideWorkingDirectories`）以主 session 的狀態為準，子代理不得改變它。
  - 理由：REQ-189 的隔離模型依賴會話層級的目錄；行程全域的改變使主 session 的寫入範圍被子代理悄悄換掉，與 FR-189-03～05、AC-189-02 不符。
  - 不採用「子代理直接禁止 EnterWorktree」：REQ 要求子代理內可觸發並顯示結果（AC-189-11），禁止會讓該條無法驗收。
  - `state::enter(...)` 的全域 worktree 狀態（D-235）同樣改為單元範圍；若 D-235 的使用者層狀態需要全域，只保留其讀取，寫入一律經單元。

**(b) TUI 冒泡：子代理的工具結果走與其他子代理工具結果相同的通道**，不另開特例。`EnterWorktree` 的結果（成功或錯誤）在主 TUI 以子代理標籤顯示，符合 AC-189-11。不改變其他子代理工具的顯示規則。

**Scope：**
1. 移除 `enter_worktree_tool.rs` 的 `set_current_dir` 呼叫；改寫單元狀態。
2. 工具執行的目錄來源改為呼叫者單元（Bash、檔案讀寫、Glob、Grep 的相對路徑）；找出所有讀 `std::env::current_dir()` 的位置並逐一改寫或列出理由。
3. 子代理結果的冒泡接上主 TUI（AC-189-11）。
4. 不改 REQ-189 條文；SA-189 的 `.worktreeinclude` 與 AC-189-01 的路徑問題不在本項。

**驗收：**
- 重跑 SA-213 的 #2、#11、#11t（PTY）。
- `-p` 探針：子代理進入 worktree 後，主 session 的 `pwd` 與主 session 的寫入判定不變。
- 新增測試：子代理進入後，主 session 的相對路徑解析仍指向原目錄；子代理的相對路徑指向其 worktree。
- `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（worktree 內執行，貼真實輸出摘要）。
- 既有 REQ-189 相關測試不退步。

**排程：** 待 PM 登錄 defect 取號後，lead 依名額派出。與 D-283、D-176 的輸入路徑無重疊，可獨立排。

## Reply

**進展（lead，2026-12-25）：** 派工單已派出：D-284 與 D-285 交 swe-20262418，單見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-285-swe-20262418.md。D-284 已 commit 899cdbddd；D-285 做法已裁決（85aca7c41）。**Done：** 派出（D-284／D-285 同一張 PR，swe-20262418）。
