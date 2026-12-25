**Task ID:** PR-813-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-284 的 PR #813（swe 分支 `D-284-swe-20262418`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0107ebb7b65fff0515da7c40787cbda0bcd9e7d9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-284 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/PR.diff | 362／62 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-813/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0107ebb7b65fff0515da7c40787cbda0bcd9e7d9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-813-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0107ebb7b65fff0515da7c40787cbda0bcd9e7d9
**Review：** FAIL

- D-284｜實作缺陷｜主 session 切換 worktree 只改 exec_cwd、不再改行程目錄，但仍有子行程繼承行程目錄，屬既有行為退化（REQ-189 FR-189-03 切換當前工作目錄）。重現 1：設定 statusLine.command 為 `git branch --show-current`，互動模式呼叫 EnterWorktree → 狀態列仍顯示原分支（stdin JSON 的 cwd 卻是 worktree），原因是 `oh-my-moda/crates/oh-my-moda-cli/src/statusline/exec.rs:50-64` 啟動 `sh -c` 未設 current_dir。重現 2：`ommd --worktree x` 啟動（`setup.rs:90` 把行程目錄切進 worktree），再呼叫 ExitWorktree `{action:"remove"}` → `tool/exit_worktree_tool.rs:103` 先刪目錄，`:161` 只呼叫 exec_cwd::set，行程目錄停在已刪除的目錄；之後 statusLine 的 git 命令因無法取得目前目錄而失敗，其他 `std::env::current_dir()` 讀取點回錯誤或空值。修法方向：statusline 以 exec_cwd::current() 設 current_dir；主 session 離開 `--worktree` 建立的 worktree 時，行程目錄需一併移回原目錄（或全部讀取點改讀 exec_cwd）；各補一則測試。

子代理隔離（目錄、worktree 狀態、不得移除主 session 的 worktree）與檔案工具的絕對路徑執行經查無缺陷；module-baseline.json 只下修。本次以靜態閱讀查證，未執行測試。

**備註：**
- `code_conventions/prompt.rs:141` 仍讀行程目錄（PR 說明已列為未做項目）；主 session 進入 worktree 後，該提示片段取自原目錄，宜併入上述修正或另開任務。
- `oh-my-moda-config` 內仍有讀行程目錄的位置（例：`permission/protected/session.rs:71`、`permission/resolve.rs:81`）；本次未逐一追到呼叫端，修正時建議完整盤點並列清單。
- `ommd forward-subagent` 路徑（`agent.rs:416`）未包 scope_unit；該命令是獨立行程、沒有要保護的主 session，不列缺陷。
- `loop_.rs:302`、`:312` 可改呼叫 `tool_events_visible()`，目前為重複條件。
