**Task ID:** PR-1239-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-403 的 PR #1239（swe 分支 `D-403-swe-20263080`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4a8e9cc9fad7326ca1ae23ebb343f6963677f20b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1239/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-403 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-403-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1239/PR.diff | 386／18 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1239/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1239/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4a8e9cc9fad7326ca1ae23ebb343f6963677f20b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1239-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4a8e9cc9fad7326ca1ae23ebb343f6963677f20b
**Review：** PASS

判定摘要：D-403-swe-20263080（PR #1239，head 4a8e9cc9fa）只改本任務的程式碼、測試與說明；未碰 handoff/（之前因改 handoff/D-403-lead.md 而 FAIL 的 72cf30b100 已以 4a8e9cc9fa 還原並重推），無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無資源／策略面路徑、無憑證。與 D-403 交接單裁決五條及 backlog.md D-403 列驗收條件對齊：reader.rs 讀取時就以固定緩衝逐位元組累積，單行超過 16 MiB 即中止連線並對 in-flight 請求回報不含伺服器內容的錯誤，不設設定、不自動重啟；stderr_tail.rs 每行僅留前 4 KiB、超過位元丟棄至換行並持續排水；connection.rs 以 Arc<AtomicBool> 共用 closed，讓 reader 跨任務標記連線關閉，shutdown() 的 grace→kill 收尾保留；d403_stdio_line_limit.rs 新增三項整合測試並以字母序登記於 tests/it/main.rs；docs/notes/swe/D-403.md 補事實筆記。GitHub quick_test 在本 head 顯示 4 passed／0 failed，故不以「測試失敗」列為 FAIL 理由（CI 未顯示失敗則不採推測性風險）。

備註：
- reader.rs 對 EOF 前未以換行結尾的最後一行不再送交處理（與 BufReader 舊行為差異）；MCP JSON-RPC 訊息皆以換行結束，視為設計取捨，非缺陷。
- stdin_close_terminates_lingering_server 測試依賴既有 fixture tests/fixtures/fake_mcp_server.py 的 "linger" 行為，未由本 PR 新增；編譯與測試結果以本 head CI（4 passed／0 failed）為準。
- stderr 截斷以 from_utf8_lossy 處理無效 UTF-8，位元邊界可能被替換字元，與 4 KiB 位元組上限不衝突。
