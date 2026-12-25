**Task ID:** PR-813-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-284 的 PR #813（swe 分支 `D-284-swe-20262418`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7a2b70f129b3a60b7a310e371abfa38084611029
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-284 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/PR.diff | 341／61 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7a2b70f129b3a60b7a310e371abfa38084611029`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-813-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7a2b70f129b3a60b7a310e371abfa38084611029
**Review：** FAIL
- D-284｜實作缺陷｜主 session 進入 worktree 後，Interrupt hook 仍拿到原專案目錄並在該處執行：oh-my-moda/crates/oh-my-moda-cli/src/turn_interrupt.rs:48 的 TurnInterruptConfig::for_session 仍用 std::env::current_dir()，而本 PR 已讓 EnterWorktree 不再呼叫 set_current_dir。重現：設定 Interrupt hook（例如 `pwd >> /tmp/h.log; git status`），互動模式主 session 執行 EnterWorktree，下一回合按 Esc（或 ommd stop、逾時）；run_agent_turn（turn_interrupt.rs:187，goal 評估走 interactive/goal_loop.rs:193）把行程目錄傳給 oh-my-moda-hooks/src/interrupt.rs:75 的事件 cwd，新增的 oh-my-moda-hooks/src/hook/spawn.rs 邏輯再以它設 current_dir，結果 hook 的 stdin cwd 與實際執行目錄都是主工作樹，不是 worktree（會改檔的 hook 會改到主工作樹）。PR 前行程目錄已切到 worktree，屬本 PR 造成的回歸，違反派工「找出所有讀 std::env::current_dir() 的位置，逐一改寫或列出理由」（此處未列）。修正：改讀 oh_my_moda_agent::exec_cwd::current()，並補「切換單元目錄後 for_session 的 cwd 指向該目錄」的測試。

查核範圍：Bash、檔案工具（FileTarget 以執行單元目錄組絕對路徑）、權限判定、環境區塊、hook 子行程、/code-review、子代理單元隔離與 D-285 顯示路徑，除上列項目外未發現需擋下的缺陷。本輪未執行任何建置或測試。

**備註：**
- 同類殘留（建議本次一併處理）：oh-my-moda/crates/oh-my-moda-agent/src/code_conventions/prompt.rs:141（agent.rs:570 每回合呼叫）仍讀行程目錄，進入 worktree 後系統提示的程式碼慣例仍取樣自原目錄；PR 說明已列為未做項目。
- oh-my-moda/crates/oh-my-moda-agent/src/agent.rs:667 的 load_claude_md 仍讀行程目錄；主 session 進入 worktree 後才建立的子代理，會載入原目錄的 AGENTS.md 階層。
- PR 說明未逐一列出其餘仍讀 std::env::current_dir() 的位置與理由（派工要求），重推時建議補上清單。
- scripts/module-baseline.json 的變更只下修基準值。
