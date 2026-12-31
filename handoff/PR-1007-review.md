**Task ID:** PR-1007-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-310 的 PR #1007（swe 分支 `SA-310-swe-20262656`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** bb698db5632dbce968ac197ffb458fb87d64baed
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1007/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-310 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-310-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1007/PR.diff | 593／176 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1007/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1007/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `bb698db5632dbce968ac197ffb458fb87d64baed`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1007-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** bb698db5632dbce968ac197ffb458fb87d64baed
**Review：** PASS

SA-310（REQ-019）：`--json-schema` 改以 `StructuredOutput` 工具取得結構化結果，所有 AC-019-01～10 已以對應的本機 mock API 整合測試覆蓋（json_schema_output.rs），且與 Claude Code 2.1.353 黑箱行為 J1～J12 對齊：schema 解析錯誤於建立會話／發出請求前 exit 1（FR-019-01、NFR-019-01）；過渡期檔案路徑保留並印棄用警告（FR-019-02、AC-019-08）；StructuredOutput 與使用者 schema 原樣的 input_schema 於所有工具過濾之後註冊，不受 --tools／代理工具清單／plan 模式影響，子代理無此工具（FR-019-03、REQ-016）；不符 schema 以 is_error 的 tool_result 回給模型並帶 JSON Pointer 路徑，回合繼續（FR-019-04、NFR-019-02）；累計 5 次失敗以 AttemptsExhausted 結束回合、subtype error_max_structured_output_retries、structured_output null、exit 1（FR-019-06、AC-019-05）；未呼叫時補一次 structured-output-enforce 提示，仍未呼叫則 structured_output null、exit 0（FR-019-05、AC-019-06）；text 格式 stdout 印 JSON 字串，json／stream-json 的 result 與 structured_output 欄位齊全，無旗標時無 structured_output（FR-019-07、AC-019-01～03、AC-019-10）；已移除 validate_input／validate_output（FR-019-08、AC-019-09）。diff 內無 scripts／hooks／.claude／.github／AGENTS.md 變動、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證、無 crates/ 外的 .rs；agent crate 已有 jsonschema 依賴，d235_support 與 turn_interrupt 簽名與新模組相容。CI build／test／lint 與 merge-guard 由合併腳本另行判定；此 head 已有 lead 回報的 13 組測試全過與 MODULE-LINT OK，不以「測試可能失敗」作為 FAIL 理由。

備註：
- 不相容變更需列入 v0.12.0 changelog（PR 說明已標註），但 docs/changelog.md 目前無 v0.12.0 版本段（最新為 v0.11.0-rc.3），changelog 歸 release 流程處理，不列為本 PR 缺陷。
- SA-076.sh 驗收腳本驗的是舊行為，PR 說明已註明合入後由 qa 依 REQ-019 改寫，不在此 PR 範圍內。
- OQ-2：非物件 schema 原樣送出，lead 已以 moda 端點回 HTTP 200 實測（PR 說明），模型對陣列 schema 的配合度為平台端未確認事項，非 ommd 缺陷。
