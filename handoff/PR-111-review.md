**Task ID:** PR-111-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-201 的 PR #111（swe 分支 `SA-201-swe-20261286`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b7bd39aa342b4f35d411c757d4517bcb9b1db1b4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-201 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/PR.part-01.diff | 1599／255 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b7bd39aa342b4f35d411c757d4517bcb9b1db1b4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-111-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b7bd39aa342b4f35d411c757d4517bcb9b1db1b4
**Review：** PASS

審查摘要：PR #111（head b7bd39aa342b4f35d411c757d4517bcb9b1db1b4）單一任務 SA-201，實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊）。新增 paste.rs（內容定址快取、佔位符展開、零寬字元移除、800 字元／3 行折疊閾值、0600 檔案權限）、paste/tests.rs（6 單元測試）、sa201_paste_collapse.rs（4 pty 整合測試，覆蓋 AC-201-01/05/06）、interactive.rs（輸入迴圈整合：bracketed paste before／佔位符／after 合併為單一輸入單元，非 bracketed ≥2 換行資料塊合併為一次提交、ECHO 重複摺疊）、main.rs（mod paste）、args.rs（--paste-cache-dir）。全部驗收條件 AC-201-01～AC-201-10 均有對應測試與實現：AC-201-01 bracketed paste 10 行單一提交且不含佔位符；AC-201-02 100 字元以下不折疊；AC-201-03 佔位符後續文字合併提交；AC-201-04 快取遺失佔位符移除並通知；AC-201-05 無 bracketed paste 5 行單一提交；AC-201-06 快取遺失佔位符移除（一般與 slash 路徑）；AC-201-07 U+200B 等零寬字元移除；AC-201-08 檔案 0600 權限與 transcript 僅顯示佔位符；AC-201-09 未動非 TTY 路徑；AC-201-10 本機 cargo test 全綠（pty 測試 4/4）。未見 crates/ 外之非編譯 .rs、未改 scripts／hooks／.claude／.github／AGENTS.md、無備份暫存檔、無巢狀重複目錄、無衝突標記。其餘 docs／handoff 文件為推進器自動交接單更新，不影響 SA-201 實作正確性。CI build／test／lint 與 merge-guard 由腳本另行判定，不併入本判定。
