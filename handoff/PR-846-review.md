**Task ID:** PR-846-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-289 的 PR #846（swe 分支 `D-289-swe-20262462`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f327666228573c89a176e7b71c8f64ff6b344c85
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-289 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/PR.diff | 1095／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f327666228573c89a176e7b71c8f64ff6b344c85`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-846-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f327666228573c89a176e7b71c8f64ff6b344c85
**Review：** FAIL

- D-289｜實作缺陷｜以下為靜態追程式碼所得（未執行），前提：cwd 為 linked worktree w1，w2 為另一個 linked worktree。(1) 刪掉既有保護且有資料遺失：`cd /abs/w2 && git reset --hard`（`git clean -fdx`、`git checkout -f` 同類；`env -C /abs/w2 git clean -fdx` 同理）修正前拒絕（`is_write_command` 命中 ` git `，第一個絕對 token 為 w2；env 寫法的第一個絕對 token 亦為 w2），修正後放行，w2 未提交內容遺失。原因：`worktree_access/bash_targets.rs:147`、`:138` 的 `cd`／`env -C` 只設 `cwd_changed`，`:151-154` 的 git／cargo 只在有路徑選項值或位置參數時產生目標；上述命令沒有目標，`write_targets` 為空。`cd /abs/w2 && git commit -am x`、`git stash`、`cargo build` 亦由拒絕變放行。違反 FR-189-24「路徑須處理…前面的 cd」「檢查命令中的每一個寫入目標」與 D-028；切換目錄後執行的 git／cargo 寫入子命令，須把該目錄（無法確定時用 Dynamic）列為寫入目標。(2) 刪掉既有保護：`git archive -o /abs/w2/out.tar HEAD`（`git format-patch -o /abs/w2/dir HEAD~1`、`git bundle create /abs/w2/x.bundle HEAD` 同類）修正前拒絕、修正後放行並寫入 w2；`-o` 不在 `PATH_OPTIONS`（`:29`），`archive`／`format-patch`／`bundle` 不在 `PATH_SUBCOMMANDS`（`:31-47`）。(3) 未達 FR-189-24（非退步，修正前亦放行）：`/bin/rm /abs/w2/f`、`/bin/cp x /abs/w2/f` 放行，`bash_targets.rs:146-160` 以完整字串比對命令名，帶路徑的命令名不判定；應取檔名比對。

**備註：**
- 變數、命令替換、`cd` 後相對路徑採 fail-closed 是依 D-289-lead.md 的 lead 裁決，但與 FR-189-24「執行時才知道的路徑、腳本內容與 `bash -c` 的字串不檢查」及「沿用 `permission/bash_files.rs` 的 `files()`」不一致；REQ-189 需由 SA 對齊，本輪不列缺陷。
- fail-closed 會擋到寫入本 worktree 的合法命令，例如 `rm *.tmp`、`echo x > "$HOME/x"`、`cd sub && touch f`。
- 詞法器把 `((i=1<<4))` 的 `<<` 當成 here-doc，後續行會被略過不判定；未加引號的 here-doc 內文中的 `$(…)` 也不解析。
- 修正 (1) 時建議在 `worktree_access/tests.rs` 加端到端案例：`cd <w2> && git reset --hard`、`env -C <w2> git clean -fdx`。
