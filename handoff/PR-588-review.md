**Task ID:** PR-588-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 MAIN-CI 的 PR #588（swe 分支 `MAIN-CI-fail-7beca136c054-revert`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d39669712cafede7b1d6367bcf74e0863dff2a05
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-588/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| MAIN-CI | /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-7beca136c054-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-588/PR.diff | 1／78 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-588/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-588/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d39669712cafede7b1d6367bcf74e0863dff2a05`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-588-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d39669712cafede7b1d6367bcf74e0863dff2a05
**Review：** PASS

判定摘要：PR #588 是對 PR #587（D-093 plugin install marketplace 查無則 exit 1）的完整 revert，diff 共 3 檔、1 新增／78 刪除，與派工單描述一致：
- install.rs：移除純名稱安裝時查 marketplace 並查無則 `exit 1` 的邏輯，恢復「從市場來源註冊（不下載、不執行 install）」既有行為，並移除 `is_plugin_in_marketplace` 樽函式。
- tests.rs：刪除 D-093 新增的 `is_plugin_in_marketplace_stubbed_returns_false` unit test。
- d093_plugin_install_marketplace.rs：刪除 D-093 整合測試檔。

自動檢查無例外（無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源／策略路徑、無憑證）。合併單未出現 REQ 編號，故無需對照 REQ 驗收條件；任務驗收條件為 main 上 CI build-test 綠燈（0 失敗），證據：merge 基準 failed=0，NEWFAIL 2（sa012_output_format ×2）僅出現在合併 PR #587 後，sa012 不呼叫 plugin install，本機重複執行 5 次全 Pass，評估為 PR #587 引入的並行時序／資源干擾，revert 後可恢復 CI 綠燈，D-093 根因由後續 swe 調查。

結論：實作正確、無明顯正確性缺陷、無刪除既有行為（revert 即恢復既有行為）、無與任務無關的改動，判定 PASS，platform 可以 merge commit 合併入 main。
