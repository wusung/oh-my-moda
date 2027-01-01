**Task ID:** PR-1231-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-150 的 PR #1231（swe 分支 `SA-150-swe-20263041`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7dade2431240716c6f79dcaf0c424db8936789f1
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-150 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-150-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/PR.diff | 1066／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1231/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7dade2431240716c6f79dcaf0c424db8936789f1`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1231-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7dade2431240716c6f79dcaf0c424db8936789f1
**Review：** PASS

SA-150（PR #1231）判定摘要：已完整讀 PR.diff（11 檔，+1066/−5）、REQ-141 正本（REQ-149 已併入，以 REQ-141 為準）、merge-platform 與自動檢查輸出。改動僅為模型切換 hook 事件本身：hook_events.rs 將 PreModelSwitch／PostModelSwitch 由 UNSUPPORTED 移至 SUPPORTED（字母序，總數 35）；新增 pre_model_switch.rs、post_model_switch.rs 與對應單元測試；hook.rs／lib.rs 註冊與 pub use（字母序）；matcher.rs 增加 to_model 比對兩手臂；cli 整合測試新增 sa150_model_switch.rs 2 例；docs/usage.md 支援事件表新增兩列。/model 與 stream-json set_model 觸發點、SessionStart resume 欄位已在 merge-platform 明確劃歸後續 PR，非本 PR 範圍，不列為缺陷。

符合 REQ-141 條文：FR-141-01/02（Pre block/exit 2/逾時阻擋切換）、FR-141-03（ask 要求確認，決策合併為 deny＞ask＞allow）、FR-141-05（Post 不回滾已生效切換、失敗不回滾）、FR-141-07（exit 碼 1 未設 onFailure 放行＋記錄失敗；設 onFailure "block" 阻擋；exit 2 阻擋；逾時無論 onFailure 一律阻擋）、NFR-141-06（多 hook 合併確定且與登記順序無關）、NFR-141-07（payload 含 from_model/to_model/source，requested_model 缺時省略）、AC-141-06 各分支、AC-141-08 頁載欄位（from/to model 均攜帶）。CI 已在同一 head 顯示 PASS（hooks 283 / config 1363 / cli sa150_ 2 項 QUICK PASS，module_lint OK），故未以測試結果作為 FAIL 理由。無新憑證、無巢狀目錄、無備份／暫存檔、無衝突標記、未改 scripts/hooks/.claude/.github/AGENTS.md。

**備註：**
- merge-platform 寫 Pre 單元測試 20 個，diff 中實際 19 個 #[tokio::test]（Post 11 個相符）；屬文件小錯，不影響判定。
- docs/usage.md:4885 的 private-key 標記為既有內容，本 PR 改動僅在第 3620–3621 行，未引入新憑證。
- pre_model_switch.rs 與 post_model_switch.rs 各自重複定義 `source_of`，且 `payload` 邏輯完全相同；代碼重複屬設計取捨，非缺陷，建議後續 simplify 時統一。
- PostModelSwitch 壞 JSON／純文字靜默放行且不記錄 failure，與 Pre 行為一致；若「失敗只回報」語義需記錄 failure，可於後續釐清，非本 PR 缺陷。
