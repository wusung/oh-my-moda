**Task ID:** PR-935-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-315 的 PR #935（swe 分支 `SA-315-swe-20262561`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d1f12d8af01e33dff024361320aed1395ea6051a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-935/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-315 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-315-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-935/PR.diff | 349／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-935/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-935/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d1f12d8af01e33dff024361320aed1395ea6051a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-935-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d1f12d8af01e33dff024361320aed1395ea6051a
**Review：** PASS

SA-315 符合 REQ-294 FR-294-04、05、07～10 與 NFR-294-01、03，AC-294-07、10、11 各有對應測試（swe 回報：`oh-my-moda-agent` 單元測試 3 passed、`sa315_` 整合測試 10 passed、`sa314_`/`sa305_`/`mcp` 迴歸綠燈、`oh-my-moda-mcp` 三個模組綠燈、`module_lint` OK）。行為核對：成功結果超過 50,000 字元或 `MAX_MCP_OUTPUT_TOKENS` 估算上限時存檔，模型收到大小、路徑與 2,000 字元預覽；`_meta.anthropic/maxResultSizeChars` 封頂 500,000 字元且不再看 token；`isError` 結果超過 11,000 字元保留頭尾各 5,000 並標示移除字數，不存檔；存檔失敗仍為成功並回傳「could not be saved」頭尾摘錄；未超過上限時結果與現行版本完全相同；截斷以 Unicode 字元計算、不切斷多位元組字元；`structuredContent` 與 `resource` 計入上限、與文字區塊重複時只計一次、圖片不計入 token 上限且存檔後保留。未改動 scripts／hooks／.claude／.github／AGENTS.md、無 handoff/ 異動、無憑證、無衝突標記。

**備註：**
- docs/usage.md 新增「MCP 工具的輸出上限」段落，已標「v0.12.0 起」；該檔此節原本不存在，無既存「v0.11.0 起」可改，與步驟 4 意圖相符。
- 宣告上限時預覽長度上限為 min(2,000, 宣告值)，且只在超過上限時觸發，屬設計取捨，非缺陷。
- 錯誤結果若不含文字區塊，`content_text` 會退化為整份 JSON 序列化；屬極端邊界且本單未覆蓋，列為已知限制，非缺陷。
