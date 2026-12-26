**Task ID:** PR-846-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-289 的 PR #846（swe 分支 `D-289-swe-20262462`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1a0716ed1b293396fc21dc4e801e09fb5b30372e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-289 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/PR.diff | 848／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1a0716ed1b293396fc21dc4e801e09fb5b30372e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-846-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1a0716ed1b293396fc21dc4e801e09fb5b30372e
**Review：** FAIL

- D-289｜實作缺陷｜以下皆為靜態追程式碼所得（未執行），前提 cwd=linked worktree w1、w2 為另一個 linked worktree。(1) 刪掉既有保護：`git worktree remove --force /abs/w2` 修正前拒絕（`is_write_command` 命中 `git `，第一個絕對 token＝w2），修正後放行，可刪掉整個 w2 與其未提交檔案；原因是 `worktree_access/bash_targets.rs:196` 的 git／cargo 只取 `push_path_options`（`:272-286`）列出的選項值，位置參數不判定（`git rm`、`git mv`、`cargo new /abs/w2/x` 同類）。(2) 刪掉既有保護且違反 FR-189-24「檢查命令中的每一個寫入目標」：`nice -n 5 rm /abs/w2/f`、`timeout 5 rm /abs/w2/f` 修正前拒絕、修正後放行；`bash_targets.rs:352-371` 只略過以 `-` 開頭的包裝選項，`5` 被當成命令名，`timeout` 不在 `WRAPPERS`（`:101`），落到 `:201` 的 `_ => {}`。(3) 本 worktree 的合法寫入被誤擋：`cd /abs/w1 && echo x > f`、`cd sub && touch f` 修正前允許、修正後拒絕；`bash_targets.rs:192`、`:220-221` 對任何 `cd` 之後的相對路徑一律回 Dynamic，字面目錄可靜態解析，不屬 lead 裁決（D-289-lead.md：變數展開、命令替換、解析失敗）的 fail-closed 範圍，FR-189-24 亦要求處理「前面的 `cd`」。修正時請為 (1)～(3) 各補單元測試。

**備註：**
- 變數、命令替換一律拒絕與 FR-189-24「執行時才知道的路徑照常執行」、「`bash -c` 的字串不檢查」不一致；依 D-289-lead.md 的 lead 裁決不列缺陷，REQ-189 需由 SA 對齊。
- 萬用字元與大括號一律拒絕：w1 內的 `rm *.tmp`、`mkdir -p {a,b}` 也被擋；裁決未明列萬用字元，建議改為判定其字面父目錄。
- FR-189-24 要求沿用 `oh-my-moda-config/src/permission/bash_files.rs` 的 `files()`、不另寫解析；本 PR 自製詞法器。該條屬 D-250 第 2 批，是否併用由 lead／SA 決定。
- `env -u X tee a` 漏判（swe 於 D-289-lead.md Reply 已自述），可與 (2) 一併修。
- 未加引號的 here-doc 內容整段跳過（`bash_targets.rs:673-692`），其中的 `$(…)` 仍會被 shell 執行但不判定。
- `tool_main_path` 的 bash 分支（`worktree_access.rs`）在正式路徑已無呼叫者，只剩測試使用。
