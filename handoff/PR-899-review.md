**Task ID:** PR-899-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-300 的 PR #899（swe 分支 `D-300-swe-20262523`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cc4374b9b16ca8dcd4c640db29b4274faec13fad
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-899/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-300 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-300-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-899/PR.diff | 146／26 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-899/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-899/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `cc4374b9b16ca8dcd4c640db29b4274faec13fad`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-899-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** cc4374b9b16ca8dcd4c640db29b4274faec13fad
**Review：** PASS

D-300：未列缺陷。改動僅圍繞 stdin_gate 高負載吞鍵修正（ask_menu 先畫無游標選單，清完早期按鍵後才顯示游標並接受回答），與 REQ-316／SA-355 的 FR-316-19／20 行為一致；草稿狀態顯示 `Send or clear your message to answer`、無游標、無 `esc to cancel`，與 bottom_bar rows() 的 Drafting 分支以及 d217／sa355／d149 的等待條件相容。唯一 Host 實作與 draw 呼叫已同步改簽名，crate 外無其他 View.cursor 用法；未碰 scripts／hooks、無備份暫存檔、無巢狀重複目錄、無憑證、無合併衝突標記。CI 的 build／test／lint 與約 34 下負載的 d149／sa355 實測（各 14 次）由 merge script 與驗收腳本另判，本審查不覆蓋執行結果。

備註：
- 首次 draw 改為 `Shown::Opening`（無游標、按鍵提示列為空白），列數不變，版面不跳動；此為設計意圖，非缺陷。
- `d217_support::wait_menu` 新增「Send or clear your message」就緒分支，相容有草稿時的 Drafting 狀態。
- 新增 `stdin_gate` 終端測試以「在 draw 回呼內送鍵」固定時序，20 種 early／answer 組合結果與負載無關。
