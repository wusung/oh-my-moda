**Task ID:** PR-993-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-332 的 PR #993（swe 分支 `SA-332-swe-20262639`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1613b143385f74c798936650440eedb12d34e26f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-993/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-332 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-332-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-993/PR.diff | 373／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-993/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-993/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1613b143385f74c798936650440eedb12d34e26f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-993-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1613b143385f74c798936650440eedb12d34e26f
**Review：** PASS

**備註：**
- 改動限於 SA-332 第 1 批（REQ-303 A 節，AC-303-01～04、06、07）：讀取 `OMMD_CUSTOM_HEADERS`，未設時後退 `ANTHROPIC_CUSTOM_HEADERS`（env.rs `lookup_env`，每程序警告一次且不印實際值），解析於 `setup/custom_headers.rs`，套用於 `anthropic.rs` 模型清單、`anthropic/response.rs` 串流訊息、`moda.rs` 聊天、`model_limits.rs` 清單查詢、`startup.rs` `--file` 下載；所有產品程式碼 `.send()` 站點均先經 `custom_headers::apply`。
- 錯誤處理：無效標頭於首個請求前結束、不重試，訊息僅含變數名、序號與位置，不含名稱與值（`InvalidHeader`；`HeaderValue::set_sensitive`；setup 僅記無冒號行的行號）。
- 衝突規則正確：已有 `Authorization` 保留（H2）、`x-api-key` 被自訂值取代（H3／H9）、`Host`/`anthropic-version` 以自訂為準、`Content-Length`/`Transfer-Encoding`/`Connection` 忽略、每個名稱只出現一次。
- CI（PR 說明；head 已含修正測試值的 commit 7b37985e8）：cli `sa332_` 6、model `custom_headers` 3、`model_limits` 6、config `env` 54，以及 d242/d258/d151/d145 通過；本會話無 Bash 與網路，無法自行重跑 CI。
- 不在本批：`API_TIMEOUT_MS`（第 2 批）、專案層 `env`（等 SA-320／REQ-297，docs 已標註不生效）、AC-303-05 跨主機重新導向移除標頭由既有 D-115 `redirect_refused` 負責。
- 自動檢查無例外：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無憑證。
