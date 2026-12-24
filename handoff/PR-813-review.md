**Task ID:** PR-813-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-284 的 PR #813（swe 分支 `D-284-swe-20262418`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** baef5d32dfc220a5be73ce5f4317eba3c055ed36
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-284 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/PR.diff | 262／56 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `baef5d32dfc220a5be73ce5f4317eba3c055ed36`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-813-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** baef5d32dfc220a5be73ce5f4317eba3c055ed36
**Review：** FAIL

- D-284｜實作缺陷｜主 session 切換 worktree 改為只寫 exec_cwd、不再 set_current_dir，但多個讀取點仍用行程目錄，造成回歸（下列路徑皆在 oh-my-moda/crates/ 下）。(1) 主 session EnterWorktree 後，hook 子行程未設 current_dir（oh-my-moda-hooks/src/hook/spawn.rs:24-42），仍在原目錄執行，stdin 的 cwd 卻是 worktree；例：PostToolUse hook 跑格式化或 `git add -A` 會改到主工作樹。子代理進入 worktree 時同樣如此。(2) 主 session EnterWorktree 後執行 `/code-review` 或 `/review`，ReviewEnv::from_cwd()（oh-my-moda-agent/src/code_review/git.rs:33-35，呼叫點 slash_commands.rs:200、203）讀行程目錄，審到主工作樹的 diff，不是 worktree 的變更。(3) 以 `--worktree` 啟動（oh-my-moda-cli/src/setup.rs:89 已把行程目錄設到該 worktree），再 `ExitWorktree` `action: "remove"`：go_back 只呼叫 exec_cwd::set（oh-my-moda-agent/src/tool/exit_worktree_tool.rs:158-164），行程目錄停在已刪除的目錄；之後 hook 子行程繼承不存在的目錄，std::env::current_dir() 回錯誤，`/code-review` 退回 "." 後無法執行 git。(4) 未達驗收：SA-213-subagent-worktree-lead.md Scope 2 與派工單 D-284 要求「找出所有讀 std::env::current_dir() 的位置並逐一改寫或列出理由」，兩份回報與 PR 說明都未列清單；上述讀取點與 code_conventions/prompt.rs:141 未改。修正方向：hook 與 ReviewEnv 改用呼叫者單元目錄；主 session 離開 `--worktree` 時行程目錄不得停在被刪除的目錄；逐一列出其餘讀取點的處置；補主 session 進入與離開後的 hook cwd、review 目標、`--worktree` remove 測試。

檔案工具（經 FileTarget 轉為絕對路徑）、Bash、bwrap 與本輪退回項目（環境區塊改讀 exec_cwd）核對無誤。本次只做靜態審查，未執行測試或重現指令。

**備註：**
- D-285 沿用既有列印路徑，子代理的工具行沒有子代理標籤；SA-213 lead 裁決 (b) 文字為「以子代理標籤顯示」，請 lead 確認是否需要。
- exec_cwd 與 UNIT_STATE 為 tokio task_local，子代理內另行 tokio::spawn 的工作會回退到主 session 目錄（swe 回報已註明）。
- 其他仍讀行程目錄、建議在清單內一併判定：oh-my-moda-agent/src/todo.rs:155、history/session_record.rs:27、cli_session_store.rs:161、copy_command.rs:180、scratchpad.rs:297。
