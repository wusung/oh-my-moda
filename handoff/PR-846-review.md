**Task ID:** PR-846-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-289 的 PR #846（swe 分支 `D-289-swe-20262462`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 39eb06276e50ae17a67855a2364aa5d5f719799d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-289 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/PR.diff | 987／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `39eb06276e50ae17a67855a2364aa5d5f719799d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-846-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 39eb06276e50ae17a67855a2364aa5d5f719799d
**Review：** FAIL
- D-289｜實作缺陷｜靜態追程式碼所得（未執行），前提 cwd 為 linked worktree w1，w2 為另一個 linked worktree。(1) `mv /abs/w2/f mine`：修正前拒絕（`is_write_command` 命中 `mv `，`tool_main_path` 取到 /abs/w2/f），修正後放行，w2 的檔案被搬走（含未提交內容，`mv /abs/w2 /tmp/x` 可搬走整個 w2）。原因：`worktree_access/bash_targets.rs:239` 與 `:279-309` 對 `mv` 只檢查目的地，來源未列為寫入目標；`mv` 會刪除來源，違反 FR-189-24「檢查命令中的每一個寫入目標」與 D-028。`-t` 寫法同樣漏掉來源。(2) 同屬刪掉既有保護：`setsid rm /abs/w2/f`、`ionice -c 3 rm /abs/w2/f` 修正前拒絕（命中 ` rm `），修正後放行，因 `bash_targets.rs:116` 的包裝命令清單不含它們，`:249` 直接忽略。`git archive -o /abs/w2/x.tar HEAD`、`git format-patch -o /abs/w2 HEAD~1` 也是修正前拒絕、修正後放行（`:123` 的 `PATH_OPTIONS` 與 `:125` 的子命令清單都未涵蓋）。

建議修正方向：`mv` 的全部位置參數（含 `-t` 寫法的來源）都列為寫入目標；`cp`、`ln` 維持只看目的地。包裝命令與 git 輸出選項補齊，或對無法辨認的命令保留修正前「第一個絕對路徑」的檢查作為後備，避免比修正前寬鬆。補上對應測試。

**備註：**
- `bash_targets.rs:625-633` 把算術式 `((y = 1 << 2))` 的 `<<` 當成 here-doc，下一行起的命令不再解析，例如換行後的 `echo x > /abs/w2/f` 會放行。
- `bash_targets.rs:765-791` 的 `until_paren` 不認 here-doc；`"$(cat <<'EOF' … EOF)"` 內文有單一撇號時，其後同一命令串的寫入可能漏判。
- `cd <w1 子目錄> && touch f`、`rm target/*`、`git add src/*.rs` 這類只寫本 worktree 的命令會被拒絕。屬 fail-closed 取捨，但 FR-189-24 要求處理前面的 `cd`，建議對字面值的 `cd` 做靜態解析。
- `install /abs/w2/a mine`、`git clone /abs/w2 /tmp/x` 只讀取 w2 卻會被拒絕。
- `/bin/rm /abs/w2/f` 這類以完整路徑呼叫的命令不判定，修正前也不擋，建議以檔名比對命令。
- FR-189-24 寫明沿用 `permission/bash_files.rs` 的 `files()`、不另寫解析；本 PR 另寫解析器，lead 裁決檔未提及此點，請 lead 或 SA 確認。
