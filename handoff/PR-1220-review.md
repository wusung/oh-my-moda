**Task ID:** PR-1220-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-427 的 PR #1220（swe 分支 `SA-427-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 06ee6ce14ab87814653fad899a5dde25772a0dc5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1220/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-427 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-427-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1220/PR.diff | 457／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1220/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1220/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `06ee6ce14ab87814653fad899a5dde25772a0dc5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1220-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 06ee6ce14ab87814653fad899a5dde25772a0dc5
**Review：** PASS

SA-427：PR #1220 全讀完畢，與驗收條件及 REQ-403 對照後判定 PASS。11 項 sa427_ 測試分別對應 AC-403-01（server_and_rate_limit_errors_return_partial_output：529/429 有文字時回成功且含 Agent terminated early、PARTIAL、MARK-PARTIAL）、AC-403-02（failure_before_any_output_reports_type_status_and_model：首請 529 回 is_error 並含 server_error、HTTP 529，無 PARTIAL）、AC-403-03（client_error_returns_no_partial_output：部分輸出後 400 回 is_error 且無 MARK-PARTIAL）、AC-403-05（body_without_message_is_not_pasted：不貼原始 JSON；非 JSON 本文保留；failure_before_any_output 亦驗無 MARK-RAWBODY），以及子代理正常完成、部分輸出超過 50,000 字元存檔、憑證遮蔽、斷線不視為 API 錯誤、主請求失敗不視為子代理失敗、錯誤時不觸發 SubagentStop。實作（category.rs、api_failure.rs、agent.rs 回報邏輯、stub 新增 Failed/Drop）覆蓋 REQ-403 FR-403-01/02/03/05、NFR-403-01，錯誤類型對照沿用 REQ-309 FR-309-23，50,000 字元上限依 REQ-294；AC-403-04（背景子代理）依 PM 裁決已移至 SA-428，本 PR 不承認。CI 證據：merge platform 記錄 sa427_ 11 通過／0 失敗（本地 cargo test）、oh-my-moda-agent --lib 1727 通過／0 失敗（QUICK PASS，run 53159707765），故不以「測試可能失敗」列 FAIL。無巢狀重複目錄、無備份／暫存檔、無衝突標記，亦未觸及 scripts／hooks／.claude／.github／AGENTS.md；docs/notes/swe/SA-427.md 僅補本任務的衝突解決與筆記。

### 備註
- checks.md 列兩處「疑似憑證」均非缺陷：sa427_subagent_api_error.rs:134 的 `sk-ant-api03-FAKEFAKEFAKEFAKEFAKEFAKEFAKEFAKE` 是 NFR-403-01 測試用的明顯假金鑰，且測試斷言 `!out.contains(secret)` 驗證其被遮蔽；docs/usage.md:4889 為既有 mTLS 說明中的「私鑰」字樣，本 PR 在 usage.md 的動處為 4787–4800 附近，未改動第 4889 行，非本 PR 引入。
- main.rs 將 `mod sa427_subagent_api_error;` 註冊於 `sa446` 之後、`safe_mode` 之前，非嚴格字母序；不影響編譯與測試，僅列為樣式觀察。
- StreamApiError 可能無 HTTP 狀態碼（category.rs 串流分支），此時中止訊息不帶 `HTTP <n>`；與 AC-403-02 有狀態碼情形不衝突，列為行為邊界，不列入 FAIL。
