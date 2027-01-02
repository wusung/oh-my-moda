**Task ID:** PR-1220-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-427 的 PR #1220（swe 分支 `SA-427-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5f9020937ab5f04251b3ac97b7bf4af8d3f91d98
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1220/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-427 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-427-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1220/PR.diff | 510／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1220/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1220/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5f9020937ab5f04251b3ac97b7bf4af8d3f91d98`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1220-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5f9020937ab5f04251b3ac97b7bf4af8d3f91d98
**Review：** PASS

SA-427：PR #1220（head 5f9020937ab5f04251b3ac97b7bf4af8d3f91d98）共 11 個檔案，510 增／8 刪，全部屬本任務；未改 scripts／hooks／.claude／.github／AGENTS.md，無巢狀重複目錄、備份暫存檔或衝突標記。合併單宣稱「與 main 可自動合併、無衝突」且 head 已合入最新 main，與檔案清單一致。

對需求與驗收條件的逐項核對：REQ-403（api_error/category.rs 分類：429／529／5xx 為 partial_ok；400／401／404 為非 partial；api_failure.rs 組成可讀中止訊息、有文字時 429／529 回成功並附 PARTIAL 註記、工具清單與部分輸出、50,000 字元上限走 output_limit 存檔（REQ-294）、原始 JSON 不貼、訊息經 redact 遮蔽（NFR-403-01））；REQ-404（tool/agent.rs 恢復 output_scan::scan 與 harness_note，依 ended 結果設定 completed／partial；skill_call.rs 對工具結果套掃描、[Subagent hand-back] 框架、harness_note 並附 status: 行）。新增 sa427_subagent_api_error.rs 11 項測試，正好對應 AC-403-01／02／03／05 與 PM 裁決 5（SubagentStop 僅在成功時觸發）；AC-403-04（背景子代理）依 PM 裁決 1 歸 SA-428，本單不實作，符合合併單說明。錯誤分類與顯示邏輯已逐行追蹤：HttpStatusError 任意狀態碼（含 529）進 category 分支；ErrorDetail::parse 會提取 error.message，故 529 顯示 server_error＋HTTP 529＋MARK-APIERR，JSON 本文不外流；連線中斷等非 API 錯誤由 inspect 回傳原錯誤，不偽裝成 Agent 中止。

**備註：**
- checks.md 標記 sa427_subagent_api_error.rs:134（openai-key）為可疑憑證，實為測試用假金鑰 sk-ant-api03-FAKE…，且該測試斷言其被遮蔽（NFR-403-01），非真實憑證外流，不列為問題。
- docs/usage.md:4929（private-key）為既有私鑰格式說明文本，不在本次 diff 變更範圍內，不列為問題。
- docs/test-reports/SA-427.md、docs/qa/SA-427.md 尚未產出，屬平台端事項（checks.md 列為預期出現、不算問題），不影響本判定。
- CI 判定由合併平台依 merge-guard 腳本另行進行；本判定僅就審查內容，不以「測試可能失敗」作 FAIL 理由。
