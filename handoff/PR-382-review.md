**Task ID:** PR-382-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-099 的 PR #382（swe 分支 `SA-099-swe-20261815`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5a2bde4a3e290848470bcd9f596c02660c3e1441
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-382/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-099 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-099-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-382/PR.diff | 258／569 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-382/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-382/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5a2bde4a3e290848470bcd9f596c02660c3e1441`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-382-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5a2bde4a3e290848470bcd9f596c02660c3e1441
**Review：** PASS

審查摘要：PR #382（SA-099-swe-20261815）實作 /context 視窗使用量視覺化（REQ-080），6 檔異動 +258/−569。已逐項對照 REQ-080 與 AC-080-01～05：網格顯示各類別百分比且總和與「已用／上限」一致（`categories_sum_matches_used`）；≥80% 顯示「接近上限」並建議 `/compact`；>100% 顯示超出量、5000 tokens 與 `/compact` 釋放建議（`render_grid_over_100_shows_over_and_release`）；`top_items` 依 tokens 遞減並附最佳化建議；`/context all` 顯示較多條目且每條帶 token 數；終端寬度 60 欄降級為列表（`width <= NARROW_WIDTH`，對應測試 `render_context_sixty_cols_degrades_to_list`）；全部以本地 token 計算、不發 API 請求（NFR-080-01）。重構方面，CLI 與 agent 端重複實作合併為 agent `context_command` 單一來源，CLI `commands/context.rs` 改為薄非同步分派層，測試遷移至 `context_command/tests.rs`（12 測試、涵蓋 AC-080-01～05），原 CLI `context/tests.rs` 刪除；slash `/context all` 傳入 `all` 參數，`dispatch.rs` 的 `run()` 改為 `await`，各呼叫站（slash_commands、dispatch、cli context）簽名皆一致。checks.md 自動項目皆無異常：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無疑似憑證。小瑕疵：`render_list` 與 `term_width` 文件註解仍寫「< 60 欄」，實際門檻現為 `<= 60`，建議併同修正註解，不影響功能正確性，列為非阻礙建議。判定為 PASS，建議平台以 merge commit 合併至 main。
