**Task ID:** PR-1233-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-193 的 PR #1233（swe 分支 `SA-193-swe-20263045`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cd816df8b88c6a9bf0103ed026213b1a76f99378
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-193 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/PR.diff | 494／58 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `cd816df8b88c6a9bf0103ed026213b1a76f99378`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1233-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cd816df8b88c6a9bf0103ed026213b1a76f99378
**Review：** FAIL
- SA-193｜實作缺陷｜`crates/oh-my-moda-agent/src/agent.rs` 共 804 行內容，超過 module_lint FILE_MAX 800（CI 必要規範）；此為新違規或基準超出均必 FAIL，swe 回報「MODULE-LINT OK」與事實不符，CI lint 不綠不可合入（webfetch.rs/agent.rs 的改動只增行未拆模組）。
- SA-193｜實作缺陷｜`crates/oh-my-moda-agent/src/tool/webfetch.rs` fetch() 以 `response.bytes().await?` 先將整體 body 讀入記憶體再截斷（webfetch.rs:162），未做到 10 MB 上限邊讀邊停；truncation 若落在多位元組字元中間，text/plain 走 `String::from_utf8` 失敗並回「binary or unsupported content type」錯誤，違反 FR-193-02「截斷並標註，不得回 binary 錯誤」。
- SA-193｜實作缺陷｜錯誤訊息洩漏完整 URL（含 userinfo 密碼與查詢字串）：`validate_url` 的 `invalid URL: {url}`、`userinfo not allowed in URL: {url}`、`URL has no host: {url}`（webfetch.rs:81/87/89）；非 2xx 回帶 `final URL: {final_url}`（webfetch.rs:157）；reqwest 連線/TLS 錯誤經 `request_error` 原樣 to_string（含 URL）。違反安全條件：錯誤／日誌不得含查詢字串與憑證；AC-193-04 userinfo 拒絕時仍把密碼印進錯誤訊息。
- SA-193｜實作缺陷｜AC-193-04 未文件化：`https://user:pass@host/` 採「拒絕」，但 docs/usage.md（repo 根目錄）未記錄 userinfo 處理方式（Grep 確認 usage.md 無 userinfo／密碼相關 WebFetch 文件），違反「擇一並文件化」。
- SA-193｜實作缺陷｜`remove_tag_block`（webfetch.rs:336 起）對 `<script\r`（境界清單無 `\r`）與 `<style-x>`（`<style` 後緊 `-` 非境界字元）提早 break，將其餘 HTML 原樣輸出，標籤與腳本內容混入純文字，FR-193-03 HTML→文字 於此類輸入失效。

**備註：**
- FR-193-07 結果欄位 {url, final_url, status, bytes, content_type, via=direct, text, answer} 已依規格實作；deny 優先於發出請求前檢查、每個 redirect URL 重新驗證 scheme／domain（安全條件）、CLAUDE_CODE_DISABLE_WEB_FETCH=1 不註冊／呼叫即拒（AC-193-03）、日誌僅 host＋path（不含 query 與憑證），皆符合。
- `text` 與 `answer` 同時回傳頁面全文（prompt 為空時完全重複），屬設計取捨（FR-193-07 並列兩欄），不列缺陷，建議後續精簡其一。
- FR-193-05「逾時／DNS／TLS 錯誤→可重試標記」尚未實作，無對應 AC，列為需求落差，不作為 FAIL 理由；內建 `Accept: text/markdown, …` 偏好標頭亦未送出，僅做 response 端內容協商，同屬輕微落差。
- 測試覆蓋建議：改環境變數測試補 `isolated!()`；AC-193-03 補「工具不註冊」斷言；AC-193-02 補經權限閘門＋bypassPermissions；補 body 上限、domain allow/ask、跨主機 redirect 到 deny 網域測試。CI quick_test（swe 回報：sa193_ 10 passed；--lib 1759 passed, 0 failed）未顯示測試失敗，不以此 FAIL。
