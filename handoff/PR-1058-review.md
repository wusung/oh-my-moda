**Task ID:** PR-1058-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-346 的 PR #1058（swe 分支 `SA-346-swe-20262717`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 485f5ec3d94c811d140a018c7837adf5db509819
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/PR.part-01.diff | 1737／56 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1058/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `485f5ec3d94c811d140a018c7837adf5db509819`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1058-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 485f5ec3d94c811d140a018c7837adf5db509819
**Review：** PASS

SA-346（PR #1058，REQ-309 FR-309-13、14、16；AC-309-09）：實作 `PermissionRequest` hook，代替使用者回答權限詢問。已逐項讀完 PR.part-00.diff、PR.part-01.diff 與 REQ-309 驗收條件。同一 head 的 CI 已綠燈：oh-my-moda-cli sa346_ 100 passed、oh-my-moda-hooks --lib 204 passed、oh-my-moda-agent --lib 1468 passed、oh-my-moda-ui --lib 通過、d196_ 49 passed、d217_ 13 passed、sa171_ 7 passed、d201_ 9 passed；sa346_ 先前一次失敗（測試把工具名稱寫成 `bash` 而非 `Bash`）已由 655b12941 修正（僅改該行測試）。

核對結果：AC-309-09 表格的全部情境（allow 執行；deny 拒絕；deny+interrupt 結束碼 1；deny 規則／dontAsk／PreToolUse 回 ask 不觸發 hook；updatedInput 改寫後重新判定、非物件參數拒絕；exit 2 不算失敗且不擋 allow；exit 1＋onFailure block 與逾時＋block 拒絕；任一 deny 即拒絕；設定檔損毀 fail-closed）皆有對應整合測試並通過。程式碼層面：hook 輸入與 matcher 比對一律經 `claude_tool_name` 轉成 Claude Code 名稱（修正前次 `bash` 永遠不符合 `Bash` 導致 17 項失敗）；互動模式下詢問畫面與 hook 並行、先決定者生效；`interrupt: true` 先記一般拒絕再結束回合，並補齊其餘工具呼叫結果；`may_approve` 攔住 AlwaysAsk 與 `always_ask` 損失，hook `allow` 對它們無效並警告，改由使用者回答或 `-p` 拒絕。未發現可重現缺陷、未達成驗收條件、安全或資料遺失問題；無與任務無關的改動、無備份／暫存檔、無巢狀重複目錄、無 crates/ 外的 .rs、無憑證。

**備註：**
- `updatedPermissions` 僅警告並忽略，與 FR-309-15 留到下一張 PR 一致，不列為阻礙。
- `-p` 且 stdin 非終端時，命中 ask 規則的呼叫由閘門直接拒絕，不喚起 PermissionRequest hook；該行為與既有詢問路徑一致，AC-309-09 的 hook 行為已在可回答的終端測試中驗證，不列為缺陷。

**沿用判定：** 舊 head 485f5ec3d94c811d140a018c7837adf5db509819 的 PASS 沿用於新 head 32cbe8c0ae5e5edc35963538c8c9a291c2d5a8a2（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。
