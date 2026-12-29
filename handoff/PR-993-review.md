**Task ID:** PR-993-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-332 的 PR #993（swe 分支 `SA-332-swe-20262639`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7b37985e8aafbebd1b756b60c681c97feed5bac5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-993/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-332 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-332-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-993/PR.diff | 367／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-993/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-993/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7b37985e8aafbebd1b756b60c681c97feed5bac5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-993-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7b37985e8aafbebd1b756b60c681c97feed5bac5
**Review：** PASS

判定摘要：SA-332（PR #993）僅實作 REQ-303 A 節（自訂標頭），未觸碰 B 節 API_TIMEOUT_MS（第 2 批）。逐項核對 AC-303-01～04、06、07：

- 變數優先與解析：OMMD_CUSTOM_HEADERS 優先，未設時退回 ANTHROPIC_CUSTOM_HEADERS 並印一次棄用警告（setup/custom_headers.rs；env.rs lookup_env 將空字串視同未設）。每行以第一個冒號切分、去除前後空白、空行忽略、同名不分大小寫以最後一個為準、Connection／Content-Length／Transfer-Encoding 被過濾（custom_headers.rs split/merge）。AC-303-01。
- 適用範圍：apply() 已接入 model list（anthropic.rs）、Anthropic Messages（anthropic/response.rs）、OpenAI 相容 chat（moda.rs）、model_limits 上下文上限查詢（model_limits.rs）、--file 下載（startup.rs）。MCP、WebFetch、更新檢查未加標頭（未碰那些路徑；子代理測試驗證 MCP 伺服器收不到自訂標頭）。AC-303-03、04。
- 與內建標頭衝突：請求已有 Authorization 時保留原憑證，不被自訂 Authorization 取代；x-api-key 由自訂值取代並可與 Authorization 並存；Host／anthropic-version 以自訂為準；每個名稱在請求中只出現一次（HeaderMap insert 替換）。AC-303-02。
- 無效內容：apply() 在送出請求前回傳錯誤，命令不發出任何請求、結束碼 1；訊息只寫變數名稱、第幾個標頭與 name/value 部位，不印名稱與值（InvalidHeader；各呼叫站以 `?` 中止）。AC-303-03。
- 保密：HeaderValue::set_sensitive(true)、錯誤訊息與 debug log 只寫行號不寫內容（setup 記錄忽略行時亦只寫行號）。AC-303-06。
- 舊名後備：新舊同時設定時以新名為準且不警告；僅舊名時生效並印一次警告（legacy_name_is_a_fallback 測試）。AC-303-07。
- 測試：cli sa332_custom_headers 6（含子代理／MCP 隔離、使用者設定檔 env、無效標頭中止、保密）、model custom_headers 3；與 PR 說明所報 CI 結果一致。

未發現可重現缺陷、未達成驗收條件、安全或資料遺失問題，亦無與任務無關的改動、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證。

備註：
- model_limits.rs fetch_list 於無效標頭時靜默回傳 None（`.ok()?`），不中止命令；屬 best-effort 的上下文上限查詢，不影響各 AC，列為設計取捨而非缺陷。
- 空字串的 OMMD_CUSTOM_HEADERS 視為未設定而退回舊名，與 env.rs lookup_env 現行行為一致。
- 本 tab 唯讀，未在本機執行 cargo test；判定以對 worktree 程式碼與 PR.diff 的逐行核對，以及 PR 說明已報告的 CI 測試結果為準。
