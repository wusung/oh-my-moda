**Task ID:** PR-1001-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-238 的 PR #1001（swe 分支 `D-238-swe-20262652`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3795bcd1adcc6e74336a32fe22fcd067590091fc
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1001/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-238 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-238-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1001/PR.diff | 378／155 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1001/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1001/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3795bcd1adcc6e74336a32fe22fcd067590091fc`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1001-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3795bcd1adcc6e74336a32fe22fcd067590091fc
**Review：** PASS

判定摘要：D-238（PR #1001）全部 18 檔已逐一讀完。改動將內建價格表改為官方單價（Opus 4.5 15→5 等，與 REQ-034「內建價格表核對」章節表逐行對應），新增 `cache_write_1h` 與 Haiku 5.5 100,000 token 長提示分級；表中無的模型（如 `moda-opus`）不再依系列名稱推測、回傳 `None`；`/usage` 與狀態列皆經 `agent::request_cost::request_usage` 換算，快取讀取／寫入計入花費，寫入依 5 分鐘／1 小時細分（無細分時以 5 分鐘計）；端點 `cache_creation` 寬鬆解析、寫入紀錄並以 `cache_creation` 物件序列化，舊紀錄照常可讀。單元測試與 d243 整合測試已同步更新（各模型五種用量各 1M 核對、名稱變體、未知名稱、長提示分級、`modelPricing`、1 小時快取寫入與接回會話花費不變）。未見可重現的正確性缺陷、未刪除既有行為、無與任務無關改動、無 scripts／hooks／.claude／AGENTS.md 變動、無備份暫存檔、巢狀目錄、crates/ 外的 .rs 或憑證。編譯相容性已以補完後程式碼逐點核對：`Usage`/`ModelUsage` 新增欄位的字面值皆同步更新（`..Default::default()` 或補欄位），`model_price_table` 呼叫點已移除或替換。CI build/test/lint 由腳本另行判定，本審查不以未直接查得的 CI 結果作 FAIL 理由。

備註：
- PR 說稱「REQ-034「內建價格表核對」」，但 REQ-034 實際標題為 `--max-budget-usd`，內建價格表核計只是其中子章節（2026-12-24 加入、交 PM 登錄）；說明不精確，屬文件小錯，不影響合入判定。
- 本 PR 補充了 REQ-034 表未列的現行模型（claude-3-haiku／3-5-haiku、claude-fable-5／mythos-5 系列、claude-sonnet-5-5／5-6 等），屬合理擴充，非缺陷。
- Haiku 3.5／3 已不在官方價頁，本 PR 保留停用前單價並新增快取寫入細分，與程式碼註記略有出入，非缺陷。
- `-p` 的快取計價、預設價、`--max-budget-usd`、不乘 1.1 確實屬 SA-034，與說明「不在本 PR（SA-034）」一致。
