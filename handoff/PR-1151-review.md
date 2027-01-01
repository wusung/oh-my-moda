**Task ID:** PR-1151-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-400 的 PR #1151（swe 分支 `D-400-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b04a0c54a10a24633cb4d1929121a8ddf632c57b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1151/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-400 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-400-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1151/PR.diff | 152／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1151/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1151/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b04a0c54a10a24633cb4d1929121a8ddf632c57b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1151-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b04a0c54a10a24633cb4d1929121a8ddf632c57b
**Review：** PASS

判定摘要：D-400（PR #1151，head b04a0c54a10a24633cb4d1929121a8ddf632c57b）的全部改動與驗收條件一致：
- `approval_prompt.rs` 新增 `fetch_host`，以 `reqwest::Url` 解析（與送出請求相同的解析器），不含帳號密碼與埠號，解析失敗寫 `(invalid URL)`；文字詢問摘要維持 `Fetch from <主機>`，未改。
- `dialog.rs` 在選單標題下一列插入 `the model wants to fetch content from <主機>`（`push`＋`fold_rows`，折行不省略），內容超過畫面高度時在原因列前再印一次主機行；剛好放得下時只印一次。
- 新增 `dialog/tests.rs` 三項單元測試（真實主機／userinfo 埠去除／(invalid URL)、長主機折行不省略、超高重印與剛好放得下只印一次）與 `cli/tests/it/d400_fetch_host.rs` 兩項 PTY 測試（拒絕不發請求、核准只發一次）；`main.rs` 依字母序加入 `mod d400_fetch_host;`。
- `docs/usage.md` 與 `docs/notes/swe/D-400.md` 同步說明，與 REQ-307 FR-307-02／AC-307-D400 及 PM 對標題下一列文字的裁決一致。

無明顯正確性缺陷、無刪除既有行為、無與任務無關的改動、無 scripts/hooks/.claude/.github/AGENTS.md 變動、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 crates/ 外的 .rs、無新增憑證。patrol.log 顯示本分支先前於 head 2c0cc23b9／0e1b6b1fa2 已判定 PASS；head b04a0c54a1 為與 main 合併後的重推，CI 尚未回報此 head 失敗，亦無「測試會失敗」的 FAIL 依據。

**備註：**
- docs/usage.md:4866 的「private-key」疑似憑證標記為既存內容，非本 PR 改動，與本判定無關，不列為 FAIL。
