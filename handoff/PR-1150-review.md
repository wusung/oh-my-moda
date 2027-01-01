**Task ID:** PR-1150-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-409 的 PR #1150（swe 分支 `D-409-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1cd5de9085be5537764cc374357b604321d0cf0a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-409 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-409-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/PR.diff | 159／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1cd5de9085be5537764cc374357b604321d0cf0a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1150-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1cd5de9085be5537764cc374357b604321d0cf0a
**Review：** PASS

判定摘要：D-409 diff 全部讀完。實作在 `ModelPolicy` 新增 `is_denied_with`、`first_available_with`、`resolve_default_with`，透過 `name_of` 回調將自訂供應商展開後的模型名稱納入封鎖與「清單順序首個未被 deny」過濾（OQ-6：不查 endpoint）；新增 `Settings::resolve_default`（settings/provider/policy.rs），先以 `resolve_alias_str` 展開別名、再以 `resolve_provider` 辨識自訂供應商，三個 Default 路徑呼叫點（load_with_report reroute 警告、model_name()、startup_model_error()）皆已改用它。驗收條件全部覆蓋：封鎖同時比對完整名稱與供應商後名稱，含別名展開後的結果；enforceAvailableModels 開啟時 reroute 跳過被 deny 條目；enforceAvailableModels 未開時預設模型不在 availableModels 仍維持不變（FR-175-07）；名稱含 `/` 但非已設定自訂供應商，行為不變（resolve_provider 未定義供應商時整串視為預設供應商模型名稱）。modelOverrides、auto 模式分類器歸 D-411，未在本 PR 觸碰。新增整合測試 d409_denied_models.rs（5 測試）與單元測試 d409_default_resolution_knows_custom_providers，測試模組已以字母序註冊於 tests/it/main.rs（d378/d409/d420 並存），與合併單記錄的 quick_test PASS 一致。未刪除既有行為：`ModelPolicy::resolve_default` 經 `&|_| None` 委派保持既有純函式行，settings/tests.rs 既有 req175_* 測試不受影響。未改動 scripts／hooks／.claude／.github／AGENTS.md；無備份／暫存檔、無巢狀重複目錄、無衝突標記、無 crates/ 外 .rs、無憑證。

**備註：**
- docs/usage.md:4865 被自動檢查標記為疑似憑證（private-key），實為 mTLS 用戶端金鑰文件格式的文件說明，非實際憑證值，且不在本 PR 改動行（本 PR 改第 6590 行新增 D-409 說明），不列為 FAIL。
- docs/notes/swe/D-409.md 為 sweep 筆記（結果、根因、教訓），與修正同一個 commit，符合合併單交代。
