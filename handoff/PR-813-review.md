**Task ID:** PR-813-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-284 的 PR #813（swe 分支 `D-284-swe-20262418`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2556936c559ab1d07fa6d7b6769792fe22e22a11
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-284 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/PR.diff | 418／62 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2556936c559ab1d07fa6d7b6769792fe22e22a11`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-813-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2556936c559ab1d07fa6d7b6769792fe22e22a11
**Review：** FAIL

- D-284｜實作缺陷｜D-285 部分：子代理的模型串流進入主 TUI 與主對話進度列。`oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs:282` 讓子代理 `render_tool_events=true`，但 `oh-my-moda/crates/oh-my-moda-agent/src/loop_/interrupted.rs:19-39` 的 `generate_once` 只看 `render_tool_events`、未套 `suppress_spinner`。重現：互動模式（TTY、固定底部區啟用、未開 forward_subagent_text）讓主 session 呼叫 Agent，子代理回覆任一段文字 → `live_reply::begin/observe/end(true)` 經 `oh-my-moda/crates/oh-my-moda-cli/src/live_reply.rs:52-60` 把子代理文字以主回覆的 `● ` 區塊即時印進對話區；同時 `stream_status::generate(record=true)` 把子代理的 thinking 與輸出 token 寫入主對話的全域 `STATUS`。違反本 PR 自訂行為「子代理的工具結果仍顯示，但不畫動畫列與中間文字」（`loop_.rs` 的 `suppress_spinner` 註解）、`live_reply.rs:36`（子代理不即時顯示）與 `stream_status.rs:3-4`（subagent 呼叫不經過這裡），屬本 PR 造成的回歸。修正：`generate_once` 的 `live` 與 `record` 改用 `tool_events_visible()`，`loop_/max_turns.rs:204` 的 spinner 一併檢查；補測試：子代理（`suppress_spinner=true`）呼叫模型後，live reply 未收到事件、`stream_status::snapshot()` 不變。

其餘核對：檔案工具（Read／Write／Edit／Grep／Glob）的相對路徑已由 `FileTarget::resolve` 以 `exec_cwd` 轉成絕對路徑；Bash、bwrap、hook、statusLine 子行程都跟隨執行單元目錄；`module-baseline.json` 只下修。本次審查只讀，未執行編譯與測試。

**備註：**
- `code_conventions/prompt.rs:141` 每回合仍讀行程目錄，主 session 進入 worktree 後，系統提示的程式碼慣例來自原目錄（PR 說明已列為未做項目），建議另開任務。
- `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs:321` 的 `current_dir_display()` 仍讀行程目錄，建議確認畫面顯示的目錄在 EnterWorktree 後是否應跟著改變，若應改變，併入本輪修正。
- `agent.rs:416` 的 `forward_subagent` 路徑未套 `scope_unit`；目前呼叫端只有獨立的 CLI 子命令，沒有並行的主 session。
- `live_reply` 與 `stream_status` 的修正請同時確認平行 Agent 呼叫的畫面。
