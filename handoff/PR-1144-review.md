**Task ID:** PR-1144-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-396 的 PR #1144（swe 分支 `SA-396-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f1a6e86458b0d508386fb4131912bbadd59ac1c7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-396 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-396-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/PR.part-02.diff | 2392／301 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1144/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f1a6e86458b0d508386fb4131912bbadd59ac1c7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1144-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f1a6e86458b0d508386fb4131912bbadd59ac1c7
**Review：** PASS

三份 diff 已全部讀完，並在 worktree 核對讀鍵迴圈、回合中監看、排隊、送出與縮放路徑。未發現可重現且須退回的缺陷。範圍符合 REQ-335 的 PR (a)；`question_card`、AC-335-19、刪除紀錄／復原／詞典斷詞依裁決不在本單。改到的既有測試（含 `sa201_bar_typed_placeholder_is_literal`）與 FR-335-10 及 lead 裁決一致。自動檢查的 `docs/usage.md:4849` 是既有的標記字串，不在本 PR 的改動段落。本次為靜態審查，未查 CI 結果，也未以測試失敗作為判定依據。

**備註：**
- `Editor::settle`（`bottom_bar/edit.rs`）搭配 `read_burst` 只等 30 ms：閒置時若方向鍵序列在 ESC 之後停頓超過 30 ms（例如慢速 SSH），ESC 會被丟掉，`[D` 會成為文字；改動前會保留到下一批。AC-335-18 的 10 ms 情境不受影響，且 `settle` 是設計指定的做法。
- 推測性風險（未實測）：`Waiter::run` 以畫面文字（`take_input_draft`）比對並可能接回草稿；逐行模式把超過 3 行的內容併成一段後，比對可能不一致而重複接上，佔位符會成為一般文字。
- 推測性風險（未實測）：短貼上改為一般字元後，若同一批讀取在 Enter 之後還有整行（無 bracketed paste 的突發輸入），`Read::Raw` 路徑會把貼上中的 `/` 行拆成命令。
- `interactive::queued::tests` 在 binary crate，swe 紀錄顯示本機只通過編譯；合併前確認 CI log 有 `a_lost_paste_never_runs_a_command` 與 `a_cached_paste_is_expanded`。
