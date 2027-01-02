**Task ID:** PR-1233-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-193 的 PR #1233（swe 分支 `SA-193-swe-20263045`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d8b0e64f0c03a09775ce6f838e0ceb8b7400b235
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-193 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-193-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/PR.diff | 881／62 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1233/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d8b0e64f0c03a09775ce6f838e0ceb8b7400b235`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1233-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d8b0e64f0c03a09775ce6f838e0ceb8b7400b235
**Review：** FAIL
- SA-193｜實作缺陷｜oh-my-moda/crates/oh-my-moda-agent/src/agent.rs：PR head 共 801 行（逐行讀取確認，結尾為空行），module_lint `len(lines) > FILE_MAX 800` → `VIOLATION file oh-my-moda/crates/oh-my-moda-agent/src/agent.rs 801 > 800` → `MODULE-LINT FAIL`，CI lint 強制，擋下合入。main 為 800 行，本 PR 淨增 1 行；合併單宣稱「800 行 ≤ module_lint FILE_MAX 800」與實測不符。
**備註：**
- AC-193-01～05 對應測試皆存在且與驗收條件一致（sa193_direct_fetch_returns_fields / via=direct；sa193_deny_domain_no_connection ＋ bypassPermissions 變體，deny 在發出請求前拒絕且連線數為 0；sa193_disabled_env_var，isolated!，呼叫即拒；sa193_file_url_rejected ＋ sa193_userinfo_url_rejected，錯誤不帶密碼與查詢字串；sa193_markdown_passed_through ＋ sa193_markdown_full_equality，text/markdown 全文相等）。webfetch.rs 串流 10 MB 上限、UTF-8 邊界截斷、remove_tag_block `\r` 與非境界比對、sanitize_redirect_url 去 userinfo 保留 query，皆有對應 unit test；error 機制與 Retryable 標記亦有測試覆蓋。
- 改動與任務相關：docs/notes/swe/SA-193.md 新增筆記；docs/usage.md 兩處補 userinfo 拒絕文件（AC-193-04）；Cargo.toml 補 futures-util（Cargo.lock 已有，可解析）；param.rs 補 webfetch 欄位；tests/it/main.rs 字母序登記 sa193_webfetch_direct。無無關改動、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無憑證、無衝突標記、無備份／暫存檔、無巢狀重複目錄。
- docs/usage.md:4887 自動檢查標記的 private-key 為預存內容（代理端點說明），本 PR 未觸及該行（本 PR 改動約在第 2033 與 6721 附近），不列為本 PR 問題。CI 測試結果未由本 tab 直接執行，上述 FAIL 僅以可重復的靜態行數判定；若 lint 已下修至 ≤ 800 行並重推，可重新審查。
