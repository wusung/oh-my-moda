**Task ID:** PR-1238-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-373 的 PR #1238（swe 分支 `D-373-swe-20263071`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 626c90bd424893f22c7a56434b1456f84b874bcb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1238/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-373 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-373-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1238/PR.diff | 364／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1238/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1238/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `626c90bd424893f22c7a56434b1456f84b874bcb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1238-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 626c90bd424893f22c7a56434b1456f84b874bcb
**Review：** PASS

本審查讀完 PR #1238（D-373-swe-20263071，head 626c90bd424893f22c7a56434b1456f84b874bcb）全部 9 個檔案、364 新增／4 刪除行：新增 slash_commands/available_skills.rs，使 `/skill available` 併入 ~/.claude/skills（使用者）與 .claude/skills（專案）技能；slash_commands.rs 重命名為 slash_commands/mod.rs 並註冊 `pub mod available_skills`；agent.rs 在暫代理建立時同步 bare 標記，並將原單獨註解行併回上一行，使總行數回到 800 行 lint 上限以內；新增 tests/it/d373_skill_available.rs 10 測試並註冊於 tests/it/main.rs；scripts/callsites.json 鍵名隨重命名更新（agent/slash_commands.rs → agent/slash_commands/mod.rs，計數與理由不變）；docs/usage.md 增加說明註記；docs/notes/swe/D-373.md 補修正筆記。

未發現可重現缺陷：無 panic／對使用者輸入的 unwrap、無錯誤被吞沒、無刪除既有行為（/skill installed 行為變更已於 docs/usage.md 註記為有意設計）、無與任務無關的改動、無備份／暫存檔、無巢狀重複目錄、無衝突標記、無新增憑證。CI 記載結果：module_lint MODULE-LINT OK 1715、callsite_lint CALLSITE-LINT OK 57、quick_test d373_ QUICK PASS 10 passed（run 53268833951），已於 head 626c90bd42 驗證，故不以測試結果作為 FAIL 理由。

**備註：**
- `/skill installed` 與 `/skill available` 共用同一分支，安裝清單也會列出使用者／專案目錄技能；此為有意設計且已於 docs/usage.md 註記，非缺陷。
- available_skills 先以目錄名去重，再以 `load_skill_from_dir` 載入後的 frontmatter 名稱寫入；極端情況（不同目錄名宣告相同 frontmatter name）可能重複列出，尚未被測試覆蓋，建議後續補測，不阻塞合併。
- docs/usage.md:4886 的 private-key 憑證旗標為既存內容（本 diff 未動該區段），不列為問題。
- 判定以本 tab 的 diff 審閱與合併單所記 CI 結果為準；未在本 tab 重新執行 build/test。
