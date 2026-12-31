**Task ID:** PR-1095-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-127 的 PR #1095（swe 分支 `SA-127-swe-20262773`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6a44e2e5e43da1e20d9195eaa6ff3a5d63648676
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1095/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-127 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-127-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1095/PR.diff | 536／24 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1095/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1095/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6a44e2e5e43da1e20d9195eaa6ff3a5d63648676`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1095-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6a44e2e5e43da1e20d9195eaa6ff3a5d63648676
**Review：** PASS

SA-127（PR #1095）：逐項閱畢 checks.md、files.txt、PR.diff、SA-127 合併單與 REQ-118 需求文件；實作與 AC 全面相符。無法載入的 hook 僅移除自身並逐項以「managed settings 區段無法解析（fail-closed: 否）：<設定檔路徑>：hooks.<事件>.<群組>.hooks.<索引>.<欄位>：<原因>，此 hook 不載入」警告；其餘群組、同事件的其他群組、其他事件與 user/project 層 hook 皆不受影響，啟動不中止（測試皆斷言 exit code 0）；`-p` 與互動模式皆以 stderr 印出同一警告；訊息不含 command 全文與環境變數值（新增端到端測試以 SENTINEL-127 / ARG-127 哨兵斷言）；PreToolUse 錯誤時同檔 permissions 移除並標記 fail-closed；Stop 與其他事件不移除 permissions。找不到執行檔由 hook_shape::missing_programs 在各層 apply 時以「<絕對路徑>：hooks.<事件>.<g>.hooks.<h>.command：找不到執行檔／不是可執行的檔案，這個 hook 執行時會失敗」警告，hook 仍載入，執行時行為不變。新增 hook_shape 單元測試與 sa127_hook_load_warnings 端到端測試（已登記 main.rs 字母序），既有 malformed_hooks_section_is_left_to_the_parser 期望值已隨本 PR 更新為逐項移除。未見 unwrap-on-使用者輸入、吞掉錯誤、刪除既有行為、與任務無關的改動、碰觸 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。

備註：
- swe 筆記記載「CI 失敗 1 項：settings::hook_on_failure::tests::malformed_hooks_section_is_left_to_the_parser」，根因是舊期望值未隨行為改變一起更新；該期望值已在本 PR commit 999977b86 中更新，本條不再構成缺陷。建議 platform 在以本 head 合併前，仍以該 head 跑完 cargo check/test/module_lint 再判。
- docs/usage.md:4668「private-key」疑似憑證為既存行（checks.md 自動檢查列出），本 PR 僅在 3507-3543 附近增補「無法載入的 hook」一節，未觸碰該行，不列為本 PR 問題。
- FR-118-08（user/project 層）PM 已裁示納入；實作以 user 層警告不帶「managed settings」前綴（格式為 `settings 區段無法解析…`）即滿足 AC-118-06「至少不標示為 managed」。

判定：PASS → 可合入 main。
