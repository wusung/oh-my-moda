**Task ID:** PR-889-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 MAIN-CI-fail-af129325f87a 的 PR #889（swe 分支 `MAIN-CI-fail-af129325f87a-swe-20262509`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f03a308a69e1dcdc6c1e82b09f2cb06150d53547
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-889/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| MAIN-CI-fail-af129325f87a | /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-af129325f87a-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-889/PR.diff | 36／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-889/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-889/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f03a308a69e1dcdc6c1e82b09f2cb06150d53547`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-889-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f03a308a69e1dcdc6c1e82b09f2cb06150d53547
**Review：** PASS

判定摘要：PR #889（f03a308a6）共 3 檔，36 新增／3 刪除，皆與任務說明一致：新增 `bottom_bar::take_input_draft()` 取出並清空 `content.input`，讓縮放時的輸入列草稿留入逐行輸出管道；將 `BUSY` 改為 `pub` 供 `bar_input.rs` 讀取；在 `Waiter::run` 中僅於 turn 期間（`BUSY == true`）將 draft 餵給編輯器，`typed` 已以 draft 開頭時避免重複，idle 時不取用避免覆蓋編輯器內容；增撰 `docs/notes/swe/MAIN-CI-fail-af129325f87a.md` 根因與修正筆記。未刪除既有行為、未碰 scripts／hooks／.claude／.github／AGENTS.md、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證。無 REQ 編號，故無需對照需求文件與驗收條文。靜態檢視未發現可重現的編譯錯誤或邏輯缺陷（`take_input_draft` 不持有他處鎖、`&Vec<u8>` 傳給 `starts_with` 會自動強制轉型為 `&[u8]`、各項條件分支皆正確）。

備註：
- `give_up` 若先於 `take_input_draft` 執行，會把草稿印進對話區，之後同一草稿又 prepend 進 pending 並送出為 `draft`；對話區殘留「dr」為既有行為保留，屬高負載時序邊界，非本 PR 回歸，不列為 FAIL，以 CI 最終判定為準。
