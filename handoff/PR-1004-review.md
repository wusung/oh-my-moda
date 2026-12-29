**Task ID:** PR-1004-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-332 的 PR #1004（swe 分支 `SA-332-swe-20262653`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ad207e660911ff73a6e69d7cd5564a079fa119ac
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1004/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-332 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-332-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1004/PR.diff | 453／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1004/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1004/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ad207e660911ff73a6e69d7cd5564a079fa119ac`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1004-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ad207e660911ff73a6e69d7cd5564a079fa119ac
**Review：** PASS

SA-332（PR #1004，REQ-303 B 節）：21 檔 diff 全部讀完。`API_TIMEOUT_MS` 經新增 `client_timeouts/api_timeout.rs` 實作：每次嘗試等待回應標頭以 `tokio::time::timeout` 計時（`ClientTimeouts::send`，供 `/chat/completions` 與串流首標頭使用）、非串流以 `non_streaming` 覆蓋整個回應（`API_TIMEOUT_MS=0` 時上限 300 秒）、收到標頭後的本體／串流閒置由 `idle` 以 `OMMD_MODEL_READ_TIMEOUT_SECS` 計時；未設變數時 client 仍設 `read_timeout`，行為與既有 120 秒預設不變；負數／非數字以 `Once` 警告一次並視為未設，超過 2147483647 者釘在該上限；逾時訊息帶變數名稱與毫秒數，錯誤分類為 `ReadTimeout`，因而依 REQ-168 重試且每次嘗試重新計時。新增 CLI 整合測試 `sa332_api_timeout.rs` 與 model 整合測試 `sa332_api_timeout.rs` 分別驗證 AC-303-09／10／11／12；`api_timeout/tests.rs` 補 `parse` 與非串流 300 秒上限單元測試；既有測試因新欄位皆補 `..Default::default()`。未見 scripts／hooks／.claude／.github／AGENTS.md 變動、備份或暫存檔、巢狀重複目錄、衝突標記、憑證，亦無 crates/ 外會被編譯的 .rs；`sse.rs` 移除 `StreamExt` 匯入後無殘留用語，`HttpStatusError::from_response` 三參數簽名與兩端呼叫者一致。

**備註：**
- FR-303-09 載明「超過 2147483647 時以該值計算」，此實作將溢位值釘在 2147483647 ms（與 `api_timeout/tests.rs` `parse("2147483648")` 期望一致），屬設計取捨，非缺陷，故不列為 FAIL。
