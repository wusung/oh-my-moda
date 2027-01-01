**Task ID:** PR-1163-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-406 的 PR #1163（swe 分支 `D-406-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2ba1d60a6a5485a5d177b3c1faa9f37b28451101
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1163/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-406 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-406-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1163/PR.diff | 298／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1163/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1163/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2ba1d60a6a5485a5d177b3c1faa9f37b28451101`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1163-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2ba1d60a6a5485a5d177b3c1faa9f37b28451101
**Review：** PASS

D-406：`-p`（headless）、遠端控制（permissions.remote）或 stdin 非終端機（管線輸入／--bg）時，PreToolUse 回 defer 即設 `prepared.denied`，固定訊息不含 hook 理由與工具參數；`prepared_gate`（pre_tool_hook.rs:194-197）在任何權限模式（含 bypassPermissions、allow 規則）前先拒絕，不讓要求暫停的工具執行。子代理與同一回合中僅被 defer 的那個呼叫受影響，其餘呼叫走一般權限流程（d406_defer_refused.rs）。有終端機的互動模式（`!headless && tty`）忽略 defer，以 `notices` 顯示警告，照一般權限流程（FR-169-02）。`permissions.remote` 欄位新增並由 remote_control 僅程式設定為 true（host_tools.rs:75、permissions_settings.rs:44-46,74）；`-p` 與遠端控制均納入 `unattended()`。REQ-169 完整 defer/resume（pending 持久化、--resume、stop_reason）屬 M3（SA-169），不在本 PR 範圍；代碼註記已說明待 SA-169 實作後改回。

CI：PR 說明記載 oh-my-moda-agent --lib 1725 項通過（run 53019937272）、oh-my-moda-cli d406_ 6 項通過（run 53020634851）；本審查未獨立重跑 CI，以該記載為準（步驟 17：CI 已顯示 PASS，不得以「測試會失敗」作為 FAIL 理由）。

備註：
- docs/usage.md:4845 自動檢查列出的 "private-key" 為文件對 CLAUDE_CODE_CLIENT_KEY_PASSPHRASE 環境變數的說明，非實際憑證，且本 PR 未修改該行（既存）。
- tests/it/main.rs 除 `mod d406_defer_refused;` 外尚加入多行 `// dNNN` / `// saNNN` 清單分隔註解（commit 07e207d154 測試清單衛生），非功能改動，不影響編譯。
- 自動檢查：無巢狀重複目錄、無備份／暫存檔、無衝突標記、未改 scripts／hooks／.claude／.github／AGENTS.md、無資源類／策略面路徑。
