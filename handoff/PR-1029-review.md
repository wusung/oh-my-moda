**Task ID:** PR-1029-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-344 的 PR #1029（swe 分支 `SA-344-swe-20262682`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d422e05d58fd0fc249d4db49ab072b2d76347bd2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1029/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-344 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-344-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1029/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1029/PR.part-01.diff | 1429／208 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1029/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1029/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d422e05d58fd0fc249d4db49ab072b2d76347bd2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1029-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d422e05d58fd0fc249d4db49ab072b2d76347bd2
**Review：** PASS

判定摘要：PR #1029（SA-344 第 2 批，head d422e05d）實作 `ommd purge` 移除 `~/.ommd.json` 專案條目、`~/.config/ommd/trusted-folders` 信任紀錄與會話 `tool-results` 存檔，對應 REQ-069 FR-069-16、17；AC-069-18 註明「需 SA-314 先合入」為需求文件註解，不影響本 PR 程式碼正確性，且 `sa344_purge_tool_results` 已完整涵蓋該驗收條件的測試。新增 `purge/stores.rs`（三檔案統一介面，條目按路徑完全比對、不含子目錄、值不印出）、`purge/target.rs`（路徑不存在仍可以原路徑清除，僅 truly 不可解析時報錯）、`purge/tool_results.rs`、`store/purge.rs`（只刪 ommd 自有檔案與連結，不跟隨連結目標、不動非自有內容，刪除順序在紀錄檔之前）、`trust/forget.rs`（以 `split_inclusive` 逐位元組保留註解／空行／非 UTF-8，`replace_if_unchanged(None)` 設 0600）、`config/file_update.rs`（以目錄而非檔案加鎖、同一行程不可重入、10 秒逾時、`replace_if_unchanged` 寫回前比對內容），並將 `mcp add/remove`、`~/.claude.json`、`trusted-folders` 納入鎖保護。28 個檔案、1429 插入／208 刪除；新增 sa344_purge_entries、sa344_purge_tool_results、sa344_support 整合測試，涵蓋路徑寫法、--all、-i、無效檔案、寫入失敗、已刪除目錄、worktree、等待鎖、並行 mcp add、連結與非自有內容保留。未發現可重現的缺陷（無輸入／狀態→錯誤結果的 file:line）、未達成的驗收條件、安全或資料遺失問題；亦無改動 scripts/hooks/.claude/.github、無備份暫存檔、無巢狀重複目錄、無衝突標記、無憑證（測試用 FAKE-KEY-MARKER 為假金鑰）。判 PASS。

備註：
- AC-069-18（工具輸出存檔）標註「需 SA-314 先合入」，屬需求文件註解，不影響本 PR。
- `trust/forget.rs` 以 permissions=None 寫入會將 trusted-folders 設為 0600，符合 FR-069-16(b)「權限維持 0600」。
