**Task ID:** PR-426-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-008 的 PR #426（swe 分支 `D-008-swe-20261886`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c40926e30bf7930df9c694118aecf1f5967d6686
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-426/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-008 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-008-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-426/PR.diff | 158／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-426/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-426/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c40926e30bf7930df9c694118aecf1f5967d6686`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-426-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c40926e30bf7930df9c694118aecf1f5967d6686
**Review：** PASS

D-008 Redo 對應退回原因 #2：`default.rs::resume_without_prompt` 只在已載入既有 session（`resolved_session` 有值且 `--continue` 或 `--resume <id>`）、無 prompt、非其他模式、stdin 非終端時生效；stdin 為空 → stdout 印續接訊息並 rc=0，stdin 有內容 → 設為 prompt 走 `--print`，其餘情況維持原 exit 2 流程，未刪除既有行為。使用的 Args 欄位均存在於 args.rs，`io`／`IsTerminal`／`Read`／`Write` 經 `crate::*` 取得（原檔已有相同用法），可編譯。新測試 `tests/d008_resume_no_prompt.rs` 逐字重現 `--resume <id> </dev/null`（rc=0、無 "no prompt given"）並驗 piped stdin 續接注入歷史，隔離 HOME／sessions／mock 端點。退回原因 #1 由已合入 main 的 PR #407 處理，需重新部署後重驗，屬部署面非本 PR 缺陷。docs/notes/swe/D-008.md 為 swe 筆記，與任務相關。無 scripts／hooks 改動、無備份檔、無憑證、無巢狀目錄。
