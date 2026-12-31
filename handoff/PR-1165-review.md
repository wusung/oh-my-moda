**Task ID:** PR-1165-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-405 的 PR #1165（swe 分支 `D-405-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c70f4c3ddd81a3f390c119b20aa7e8dce5b844da
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-405 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-405-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/PR.diff | 380／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c70f4c3ddd81a3f390c119b20aa7e8dce5b844da`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1165-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c70f4c3ddd81a3f390c119b20aa7e8dce5b844da
**Review：** PASS

D-405（PR #1165）：已依步驟讀完 checks、files、合併單與全部 diff，並逐條核對驗收條件。實作與需求相符：
- 帶 `if` 的 hook 不能核准：PreToolUse 的 allow/approve 改為視為沒有決定（decision.rs 的 withhold_approval，約 626-630 行；hook.rs 約 610-612 行在條件存在時呼叫），PermissionRequest 的核准與其中的 updated_input 不被採用（permission_request.rs 約 644-645 行）。
- updatedInput 仍會寫回，改寫後的輸入照一般權限流程重新判定；拒絕、詢問、結束碼 2 等照舊生效（d405_hook_if.rs 測試皆涵蓋）。
- 設定檔、外掛、代理定義、HTTP hook 四種來源皆適用；每個檔案、每個事件警告一次，訊息不含條件與命令內容（hook_command.rs condition_warnings 約 571-586 行，hook_policy.rs 約 598 行；load.rs 的 effect_of 與警告文字已補「但不能核准」）。
- docs/usage.md 與新增 docs/notes/swe/D-405.md 已同步說明行為變更與已知限制。

未發現正確性 bug、已刪除的現有行為、與任務無關的行為改動、scripts／hooks／.claude／.github／AGENTS.md 的流程檔改動、備份暫存檔、巢狀重複目錄、crates/ 外的 .rs，或憑證。tests/it/main.rs 只增測試模組宣告與分隔註解，無行為改動。合併單所載 CI（config 1329 項、agent 1724 項、cli d405_ 10 項）已通過，故不以測試結果列為 FAIL 理由。判定 PASS，可合入 main。

備註：
- docs/usage.md:4845 的 `CLAUDE_CODE_CLIENT_KEY_PASSPHRASE` 為既有環境變數文件，不在本次 diff 變更範圍（本次只動第 696 行附近的 `if` 欄位段落），也非實際金鑰，不列為本單缺陷。
- PR 併入的 TESTLIST 提交（07e207d154）只在測試清單加分隔註解，不改行為，不列為缺陷。
- D-405.md 記錄的「已知」行為（另一個不帶 `if` 的 hook 回 allow 時，帶 `if` 的 hook 的改寫會隨之核准）屬本 PR 止血設計的已知限制，非缺陷，後續 PR 再實作 `if` 比對。
