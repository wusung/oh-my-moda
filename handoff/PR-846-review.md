**Task ID:** PR-846-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-289 的 PR #846（swe 分支 `D-289-swe-20262462`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3718f2253e98ed7f28c6e75878ad84d8190d7a8c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-289 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-289-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/PR.diff | 1412／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-846/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3718f2253e98ed7f28c6e75878ad84d8190d7a8c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-846-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3718f2253e98ed7f28c6e75878ad84d8190d7a8c
**Review：** FAIL
- D-289｜實作缺陷｜靜態追碼（未執行），cwd=w1。(1) `git bundle create /abs/w2/f HEAD`、`git diff --output /abs/w2/f` 修改前拒絕、現在放行並寫入 w2（FR-189-24、D-028）：`bash_targets/scope.rs:39-44` 與 `bash_targets.rs:189-206` 未涵蓋。(2) `cd ~/<w1路徑> && git add src/a.rs`（或 `echo x > f`）被誤拒，應放行：`bash_targets/cwd.rs:25-27` 不展開 `~`，之後相對路徑一律 Dynamic。

摘要：上一輪退回的兩項（包裝命令目錄還原、`cargo install --root／--path`）在程式與測試中已修正。兩項缺陷都在 `oh-my-moda/crates/oh-my-moda-agent/src/tool/worktree_access/` 下。

修正方向：(1) 補 `git bundle create <file>` 的輸出檔，以及 git `diff`／`log`／`show` 的 `--output`（獨立與 `=` 兩種寫法）。(2) `cd` 目標的 `~/` 先依 `classify` 的規則展開，再走絕對路徑分支。兩項各補拒絕與放行的測試。

**備註：**
- `git bundle create` 在 PR 說明的「已知未涵蓋」列出；它是本 PR 造成的放行退步，所以仍列缺陷。
- lead 在 `handoff/D-289-round-limit-lead.md` 對 head b03da7d5 的裁決要求「子殼層／`cd` 之後的相對路徑一律拒絕」；目前實作改為解析絕對與相對 `cd`，與該裁決不一致。上列第 (2) 項若依該裁決屬預期拒絕，需 lead 明示取捨；第 (1) 項不受影響。
- FR-189-24 寫明沿用 `permission/bash_files.rs` 的 `files()`、不另寫解析；本 PR 自寫解析器（lead 於 `handoff/D-289-lead.md` 裁決以 shell 語法解析）。建議 SA 修訂條文，或 lead 重評做法：多輪退回都出在自寫解析器的漏列。
- `/bin/rm /abs/w2/f`、`/usr/bin/tee /abs/w2/f` 以完整路徑呼叫時不判定（命令名只比對字面值）；修改前也放行，屬既存缺口。
- 推測性風險：`git commit -m "$(cat <<'EOF' … EOF)"` 的 heredoc 內容含單一撇號時，`until_paren` 會把它當引號起點，吞掉後續的 `&& rm …`；建議補測試。
- `cd sub | true; echo x > f` 的 `cd` 實際在管線子行程，解析器仍沿用到後段。
- `$HOME/…` 一律視為 Dynamic 而拒絕（含寫到自己 worktree），符合 lead 的 fail-closed 裁決，但與 FR-189-24「須處理 `$HOME`」有落差。
- `cd .. && git commit`、`rm *.log` 這類寫法會被 fail-closed 拒絕，屬設計取捨。
