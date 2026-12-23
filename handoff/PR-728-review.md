**Task ID:** PR-728-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-223 的 PR #728（swe 分支 `D-223-swe-20262340`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 682e0c39169c43e7f66df49af717c0beb2468e85
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-728/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-223 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-223-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-728/PR.diff | 332／69 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-728/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-728/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `682e0c39169c43e7f66df49af717c0beb2468e85`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-728-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 682e0c39169c43e7f66df49af717c0beb2468e85
**Review：** PASS

摘要：完整 diff 已讀完，並對照 REQ-298 FR-298-10「規則對應」與 AC-298-53。本審查為讀碼，未執行測試；測試結果以 CI 為準。

規則對應：`CommandUse` 的三種用途與對應表一致。只寫入的目標只比對 `Edit`；`cp`、`mv` 的來源與 `sed -i` 的目標兩種都比對；其他讀取來源與硬連結的來源只比對 `Read`；`ln -s` 不檢查。deny 與 ask 走同一段判定。

檔案工具不變：`subject_applies` 的邏輯沒有改動，`restricts()` 只是把適用判斷與路徑比對拆開，結果相同。`for_command()` 固定傳入 `AccessKind::Read` 不影響結果，因為路徑比對只區分是否為 `Search`（`matcher.rs:110`）。`restrictions_agree_with_evaluate` 保留，內容未改。

測試：表中每一格都有 deny、ask 與無規則對照組，並以磁碟結果判定；另涵蓋 `cp .env.example .env`、複合命令、管線、子 shell、子代理與 hook 改寫。移除的 `read_deny_also_blocks_writing` 與新條文相反，且已由新測試取代。

範圍：`docs/usage.md` 已寫明只 deny `Read` 時命令仍可覆寫或刪除該檔，與程式行為一致。沒有無關改動、scripts／hooks 改動、暫存檔或憑證。
