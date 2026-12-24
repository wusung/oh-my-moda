**Task ID:** PR-813-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-284 的 PR #813（swe 分支 `D-284-swe-20262418`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 243916fe94e8469be8ac870c16c7fd3e13ff18e0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-284 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/PR.diff | 230／55 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `243916fe94e8469be8ac870c16c7fd3e13ff18e0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-813-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 243916fe94e8469be8ac870c16c7fd3e13ff18e0
**Review：** FAIL
- D-284｜實作缺陷｜環境區塊仍讀行程目錄：agent.rs:560 經 environment_injection.rs:67 的 capture_environment() 以 std::env::current_dir() 取得 cwd、git_branch、git_dirty，run_messages（agent.rs:611）每次 run 重建 system prompt。主 session 執行 EnterWorktree 後，Bash 與檔案工具已在 worktree 執行，但下一輪系統提示仍宣告專案根目錄為 cwd 與其分支、dirty 狀態；子代理啟動時的環境區塊同樣錯誤。PR 前 set_current_dir 會連帶改變此處，屬本 PR 造成的回歸。PR 已把 Bash、判定、statusline 改讀 exec_cwd::current()，唯獨此處漏改，新增測試亦未覆蓋。修正：capture_environment 改讀 crate::exec_cwd::current()，並補「進入 worktree 後 env 區塊 cwd／branch 指向 worktree」的測試。

判定依 PR diff 與 PR worktree（/home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418）讀取；本輪只有唯讀工具，未執行 cargo build／test，編譯正確性未驗證。D-285 部分（suppress_spinner、erase_parent_spinner、set_render_tool_events）審查無缺陷；progress_line::erase 存在；改檔後無殘留 env:: 引用。非阻擋的殘留：history/session_record.rs:27 仍以行程目錄寫入會話 cwd，主 session 進入 worktree 後會記成專案根目錄，建議於同一修正一併改讀 exec_cwd。
