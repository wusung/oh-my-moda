**Task ID:** PR-310-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-084 的 PR #310（swe 分支 `SA-084-swe-20261686`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6f867df810aee9bfb90830866f7a45a734afbf2d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-310/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-084 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-084-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-310/PR.diff | 40／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-310/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-310/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6f867df810aee9bfb90830866f7a45a734afbf2d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-310-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6f867df810aee9bfb90830866f7a45a734afbf2d
**Review：** PASS

SA-084：PR #310 完成對 AC-064-02/04 退回原因的重做。`build_status_report` 的 `logged_in` 改為 `source.logged_in() || !credentials.is_empty()`，單一 provider 階段以憑證庫是否持有任何憑證為準，不再因 active_provider 與憑證檔 provider 名稱不等（`nim/nemotron-3.5-super-120b` vs `moda`）而顯示 `loggedIn:false`；`method`/`source` 仍由 `resolve_auth_source` 決定，與 FR-221-08 權威順序不衝突。單元測試改為斷言任一憑證存在即 logged_in:true，驗收腳本步驟 2 改以真實 stdin 金鑰走 login→status→logout 鏈並驗證 loggedIn:true 與 account 識別，步驟 4 的 0600 檔判斷在登出後仍成立（remove_all 清空後以 0600 重寫空檔）。逐條核對 REQ-064 AC-064-01～05：未登入 loggedIn:false 且 exit 0 未退化；登入後 status --json 含 loggedIn:true 與 account；logout 後 loggedIn:false；未登入 logout 冪等 exit 0；憑證檔 0600；login stdin 取消/逾時輸出明確錯誤、exit 1、不寫檔。檢查覆蓋：無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、未改 scripts／hooks／.claude／.github／AGENTS.md、無資源／策略路徑、無實際憑證進檔（SA-084.sh:23 的 sk- 字串為測試用假金鑰）。PASS → 可由 platform 以 merge commit 合併入 main。
