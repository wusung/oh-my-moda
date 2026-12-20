**Task ID:** PR-456-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-036 的 PR #456（swe 分支 `D-036-swe-20261917`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 022390187cfb19c664f88b5192a4d60a851cc548
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-456/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-036 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-036-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-456/PR.diff | 739／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-456/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-456/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `022390187cfb19c664f88b5192a4d60a851cc548`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-456-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 022390187cfb19c664f88b5192a4d60a851cc548
**Review：** PASS

D-036 摘要：改動符合 #1d 驗收（linger server 且工具執行中，ommd 結束後 2 秒內 server 消失）。做法是新增 `child_registry`：用固定 64 格 atomic 表記錄子程序的 pid 和 stdin fd，並在 atexit 與 SIGINT／SIGTERM／SIGHUP 時依序關 stdin、等 GRACE、送 SIGTERM、再等、送 SIGKILL、waitpid 回收。signal handler 只用 async-signal-safe 呼叫（close／kill／waitpid／nanosleep），結束後還原預設處置並 re-raise，所以 ommd 的結束狀態不變。訊號 handler 只裝在處置仍為 SIG_DFL 的訊號上；repo 內只有 `commands/mcp/serve.rs` 用 tokio::signal::ctrl_c，而該模式不 spawn MCP client，不會被串接影響。與 SA-267 的合併方式正確：stdin 改成 `Arc<Mutex<Option<ChildStdin>>>`，`write_line` 遇到 None 回 BrokenPipe，reader.rs 只改型別；Drop 同時 abort reader 並 unregister；shutdown 先 forget_stdin 再 take，避免 fd 被關兩次；exited() 只在 wait 成功時 unregister，減少 pid 被系統重用後誤殺的風險。測試涵蓋 pool.shutdown（linger／stubborn）、process::exit（linger／stubborn）、SIGTERM（re-exec 子程序，並驗證仍死於 SIGTERM），以及 `ommd -p` 黑箱（d036_mcp_shutdown）。依賴都已就位：mcp crate 新增 libc，cli 的 dev-deps 原本就有 libc、tempfile、serde_json。非 Unix 平台由 stub 提供 no-op。crates/ 外只有 docs/notes/swe/D-036.md（swe 筆記）。沒有 scripts／hooks 改動、備份檔或憑證。McpClientPool::shutdown 目前沒有接到呼叫端，但退出時的清理已由 atexit 負責，不影響驗收。
