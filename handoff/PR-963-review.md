**Task ID:** PR-963-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-355 的 PR #963（swe 分支 `SA-355-swe-20262596`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 051387f8f416cd2e9a9d46a775f4083300950417
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-963/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-355 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-963/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-963/PR.part-01.diff | 1216／35 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-963/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-963/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `051387f8f416cd2e9a9d46a775f4083300950417`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-963-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 051387f8f416cd2e9a9d46a775f4083300950417
**Review：** PASS

SA-355（PR #963，head 051387f8f416cd2e9a9d46a775f4083300950417）：全部 15 個變更檔已逐一覆閱。13 個為 crates/ 內的 Rust 原始碼與測試（會編譯），2 個為與任務相關的文件（docs/notes/swe/SA-355.md、docs/usage.md）。無 crates/ 以外的 .rs、無對 scripts／hooks／.claude／.github／AGENTS.md 的改動、無備份／暫存檔、無巢狀重複目錄、無合併衝突標記、無疑似憑證，與自動檢查結果一致。

實作符合合併單（SA-355-merge-platform.md）與 PR 說明所列的 REQ-316（FR-316-10～17、25）與 AC-316-11～14：`Answer::SaveRule(Vec<String>)` 支援多條規則一次寫檔，新增 `Answer::AutoMode` 切換 auto 模式（選單順序 Yes → 存規則 → auto → No），fail-closed 時不提供 auto；`local_rules::add_allows` 採全部先驗證、一次寫入（all-or-nothing）；`suggest` 產生 Bash 候選規則並經效果檢查與必要性縮減，拒絕寫入程式、變數／命令替換、群組、超過 5 條等；外部 `cd` 存精確規則 `Bash(cd <原文>)`，相對路徑與家目錄／根目錄／其上層皆不提供；本次會話規則先入記憶體再寫檔，寫入失敗僅警告且不影響本次會話。全部邏輯（suggest.rs、offers.rs、local_rules.rs、dialog.rs 及兩份整合測試、單元測試）已逐條覆閱，未發現可重現的正確性缺陷（無使用者輸入導致的 panic/unwrap、無錯誤被吞掉、無刪除既有行為、無與任務無關的改動）。

CI 結果：全部測試通過（sa355_ 37、d184_ 31、d219_ 18、offers 20、approval_prompt 40、local_rules 17、bash 128、suggest 25，失敗 0；module_lint OK 1262），merge-platform 單所列驗收條件皆達成。

**備註：**
- B3（修改規則、`tab to amend`）與 `allowManagedPermissionRulesOnly` 未做，PR 說明與文件已標註「尚未涵蓋」，屬後續單範圍，不阻本次合併。
- docs/usage.md 中關於全域忽略檔（core.excludesFile）的段落為既有行為描述，非本 PR 新增風險。
