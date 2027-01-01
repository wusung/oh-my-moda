**Task ID:** PR-1191-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-414 的 PR #1191（swe 分支 `D-414-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2377dcc6301180a19ef16a1627b06471e7e073b5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-414 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/PR.diff | 780／64 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2377dcc6301180a19ef16a1627b06471e7e073b5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1191-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2377dcc6301180a19ef16a1627b06471e7e073b5
**Review：** PASS

判定摘要：PR #1191（D-414，head 2377dcc63）實作「managed 設定損毀時中止啟動、鍵型別錯誤取最嚴格值」，全部改動圍繞 D-414 驗收條件與 REQ-164 FR-164-10（2027-01-01 修訂）/REQ-167 AC-167-07，無與任務無關的改動，亦無 scripts／hooks／.claude／.github／AGENTS.md 變更，無備份暫存檔，無巢狀重複目錄，無衝突標記；docs/usage.md:4878 為既有 mTLS 文件並非本 PR 引入憑證。

逐條核對 D-414 驗收條件：
- managed 檔讀不到／非合法 JSON／頂層非物件／deniedModels 型別不可解讀 → 結束碼 1 不啟動（setup/managed_gate.rs、managed_policy.rs load/apply）；--safe-mode／--bare 同樣中止（can_recover 不包含它們）；錯誤僅印路徑與鍵名/行列，不印檔案內容（Abort 顯示與 unit 測試 unreadable_files_abort_without_quoting_content）。
- --version／--help 在 managed_gate 之前即結束（main.rs 117-120、clap）；update／install／doctor 經 can_recover 放行；doctor 透過 doctor_warnings 列出中止原因（managed_gate.rs doctor_warnings）。
- 鎖定類鍵型別錯誤取最嚴格值並警告、null 視為未設（managed_policy.rs apply 與 KEYS 表）。
- availableModels 為 []／null／僅保留字 → 只剩管理者預設模型（policy_layers.rs resolve_available 與 provider/policy.rs model_allowed、admin_default_models）。
- managed 啟動讀一次快照，執行中改檔不重讀（link_registry read_to_string/exists、managed_path is_absent 以 SNAPSHOT OnceLock 為準）。
- 使用者層／專案層損毀行為不變（d179 assert_user_file_broken；managed_policy 僅作用於 managed 路徑）。

測試：新增 d414_managed_abort.rs（240 行）與 managed_policy/tests.rs、policy_layers/tests.rs 單元測試；d174/d177/d179/sa359/sa395 對齊新啟動契約。相關測試於重推後已 QUICK PASS（d177 12 項、sa395 23 項），故不以「測試可能失敗」作為 FAIL 理由。

無可重現的缺陷、無未達成驗收條件、無安全或資料遺失問題，故判 PASS。

備註：
- deniedModels 寫成含非字串元素的陣列（如 [5]）會過濾並警告而不中止；此為受測行為（managed_policy/tests.rs denied_models），與「直接為數字/布林/物件則中止」並列，屬設計取捨而非缺陷。
- allowManagedHooksOnly 等鍵僅在此 PR 做型別收斂，實際執行面限制歸 REQ-167 後續落地，本 PR 不過度實作。
