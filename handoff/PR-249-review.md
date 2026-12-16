**Task ID:** PR-249-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-083 的 PR #249（swe 分支 `SA-083-swe-20261557`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 574a5e12eb8e6b4a83bbf8272d122b75f02663ad
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-249/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-083 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-249/PR.diff | 67／50 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-249/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-249/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `574a5e12eb8e6b4a83bbf8272d122b75f02663ad`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-249-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 574a5e12eb8e6b4a83bbf8272d122b75f02663ad
**Review：** PASS

本單任務 SA-083（PR #249）判定為 PASS。修正將 uninstall/enable/disable 的註冊查詢改用共用的 `state::find_plugin`，使本地路徑安裝以目錄名稱（display_name）做查詢鍵，與 install.rs 的註冊去重鍵一致，消除 `ommd plugin install ./foo-plugin` 後以 `./foo-plugin` 執行 uninstall/enable/disable 會 PLG_*_NOT_FOUND，導致外掛無法停用／啟用／移除的缺陷（違反 FR-063-03／FR-063-05，即 PR #249 先前 review agent FAIL 的原因）。

其餘改動均符合 REQ-063 與驗收條件 AC-063-01～AC-063-05：args.rs 為 Uninstall 增加 `remove` 別名（FR-063-05）；init.rs/validate.rs 錯誤輸出改為 `Error: <code> <message>` 機器可解析格式並非零退出（NFR-063-04，同時修正 init 失敗先前靜默 `return` 導致 exit 0 的問題）；install.rs 成功訊息改印 display_name 並補上 PLG_* 錯誤碼；SA-083.md 追加結果／根因／教訓筆記（checks.md 允許的 docs/notes 檔）。未碰觸 scripts／hooks／.claude／.github／AGENTS.md，無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證。本機驗收 cargo check / cargo test / module_lint 均通過（唯一測試失敗為預先存在 flaky、隔離重跑 3/3 通過，與本次 plugin 改動無關）。
