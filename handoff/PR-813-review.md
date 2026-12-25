**Task ID:** PR-813-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-284 的 PR #813（swe 分支 `D-284-swe-20262418`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 40c83b8341a5b7634afa30dd83c7ba05a87367d1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-284 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/PR.diff | 299／58 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `40c83b8341a5b7634afa30dd83c7ba05a87367d1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-813-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 40c83b8341a5b7634afa30dd83c7ba05a87367d1
**Review：** FAIL
- D-284｜實作缺陷｜下列路徑皆在 oh-my-moda/crates/ 下，均可重現。(1) 子代理可刪掉主 session 正在使用的 worktree：`scope_unit`（oh-my-moda-agent/src/tool/worktree_access/state.rs:75-78）把主 session 的狀態（含 `Entry::Created`）複製給子代理。主 session 以 `name` 進入 worktree（無變更）後呼叫 Agent，子代理執行 `ExitWorktreeTool {action:"remove"}`，通過驗證並刪除目錄與分支（tool/exit_worktree_tool.rs:103-106），但只清子代理的狀態與目錄。主 session 的 exec_cwd 與會話狀態仍指向已刪目錄，之後 Bash 以該目錄為 `current_dir` 啟動失敗（tool/bash.rs:108-111）。PR 前全域狀態與行程目錄會一併回到原目錄。違反 D-284 派工「ExitWorktree 只改寫呼叫者單元的狀態、子代理不得改變主 session 目錄」。(2) statusLine 命令未設 `current_dir`（oh-my-moda-cli/src/statusline/exec.rs:50-64）：statusLine 設 `git branch --show-current`，主 session `EnterWorktree name=x` 後 stdin JSON 的 `workspace.current_dir` 是 worktree，命令仍在原目錄執行，顯示原分支（PR 前顯示 `worktree-x`）。`--worktree` 啟動後以 `ExitWorktreeTool remove` 離開時，行程目錄是已刪除的目錄，該命令內的 git 直接失敗。(3) Interrupt hook 仍取行程目錄（oh-my-moda-cli/src/turn_interrupt.rs:48-50，每回合經 `agent_interrupt_config` 建立）：主 session 進入 worktree 後的下一回合按 Esc，Interrupt hook 收到原目錄的 `cwd`，並因本次 spawn.rs 的修改在主工作樹執行（例：hook 跑 `git stash` 或 `git add -A` 會動到主工作樹）。與第 2 輪退回的 hook 缺陷同類。修正方向：子代理對繼承自主 session 的 worktree 拒絕 `remove`；statusLine 與 Interrupt 的目錄改讀 `exec_cwd::current()`，各補一則測試。

摘要：第 2 輪退回的兩項（hook 子行程、`/code-review`）已修正，檔案工具以執行單元目錄組成絕對路徑，未見問題；D-285 未見缺陷。本次只做靜態審查，未執行測試。

**備註：**
- oh-my-moda-agent/src/code_conventions/prompt.rs:141 仍讀行程目錄，主 session 進入 worktree 後，慣例提示取自原目錄（PR 說明已列為未做，建議另開任務）。
- oh-my-moda-agent/src/agent.rs:667 `load_claude_md` 與 agent.rs:269 的 output styles 讀行程目錄；主 session 進入 worktree 後建立的子代理，改從原目錄載入 AGENTS.md（PR 前隨 worktree）。建議併入同一次修正盤點。
