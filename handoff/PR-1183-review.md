**Task ID:** PR-1183-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-095-diag 的 PR #1183（swe 分支 `D-095-diag-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f084c7d77d865a0db0476c189c04b06a8302d39a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1183/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-095-diag | /home/ubuntu/Workspace/oh-my-moda/handoff/D-095-diag-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1183/PR.diff | 58／32 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1183/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1183/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f084c7d77d865a0db0476c189c04b06a8302d39a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1183-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f084c7d77d865a0db0476c189c04b06a8302d39a
**Review：** PASS

判定摘要：PR #1183 僅改測試支援碼（d095_worktree_permissions.rs 的斷言；d235/d248/d251 support 模組），未觸碰產品程式碼，也未放寬任何斷言——反而在 d095 新增「結束碼必須為 0」的要求。`Out` 新增 `stdout`、`exchanges` 兩欄並套用 `#[derive(Default)]`；全檔以結構體語法建構 `d235_support::Out` 的位置（`finish`、d248_support 兩處、d251_support 一處）皆已列齊欄位或以 `..Out::default()` 補齊，不會造成編譯失敗；`read_request` 仍作為 `try_read_request` 的包裝保留，`sa031_support`/`sa346_prompt_print` 的匯入不受影響；其他測試模組的 `Out` 為本地型別，不衝突。失敗時會印出結束碼、stderr、stdout 尾端 2000 字元與 stub 處理紀錄，Stub 並會把讀取／JSON 錯誤與 404 記錄進 `exchanges`，達到「l3 測試失敗時印出完整診斷」的目的。無 REQ 編號，故無需核對需求；與 checks.md 自動檢查一致（無 scripts/hooks/.claude/.github/AGENTS.md 變更、無 crates/ 外的 .rs、無備份暫存檔、無衝突標記、無憑證）。

**備註：**
- 本 PR 不修正 l3 偶發失敗的根因，只改善失敗後的診斷資訊；根因釐清屬後續工作，不影響本判定。
- 合併單引用的 CI 執行號碼（d095 16 項／run 53024564856、d235 28 項／run 53027862618、d248 20 項／run 53028431803、d251 13 項／run 53044946840）由合併流程腳本驗證，本單不以此作為 PASS 的單獨依據。
