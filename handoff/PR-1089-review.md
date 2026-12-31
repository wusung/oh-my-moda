**Task ID:** PR-1089-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-168 的 PR #1089（swe 分支 `D-168-swe-20262764`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 81104b367e521798d756f2f5a145e1618b1808b7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1089/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-168 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-168-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1089/PR.diff | 400／10 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1089/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1089/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `81104b367e521798d756f2f5a145e1618b1808b7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1089-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 81104b367e521798d756f2f5a145e1618b1808b7
**Review：** PASS

D-168 單一任務，PR #1089 head 與本單記錄一致。已全部讀完 PR.diff（8 檔，+400/−10）與 REQ-175（FR-175-02、AC-175-16、OQ-9），並逐條核對實作：

- `policy_layers.rs`：新增 `PolicyRaw.has_keys`，`take_policy_keys` 填 `!obj.is_empty()`；新增 `managed_enforce(layer)`，`has_keys` 為 false（`{}` 或不存在）時回 `None`，否則回 enforce 引用；`resolve_enforce` 改以 `managed.is_some()` 判定 `managed_present`：managed 存在但未設 enforce → 視為 false、file 層有設時恰一條「managed settings 存在但未設 enforceAvailableModels，視為 false；已忽略 {src} 的設定」並忽略 file；managed 有設 enforce（含型別錯誤）→ managed 勝出、沿用「已由 managed settings 設定，已忽略」；`{}`／不存在 → 讀 file、無忽略警告。與 FR-175-02／AC-175-16 行為表完全一致。
- `merge.rs`：`resolve_enforce` 第一引數改為 `managed_enforce(managed.as_ref())`，`merge_and_validate` 行數與 main 相同，無其他改動。
- `settings/tests.rs`：`load_policy_isolated` 改 `pub(super)` 供 `policy_layers/tests.rs` 複用，無行為改動。
- 新增 `settings/policy_layers/tests.rs` 6 項 `d168_*` 單元測試與 `cli/tests/it/d168_managed_enforce.rs` 3 項端到端測試，`tests/it/main.rs` 依字母序登記；警告計數同時要求含「enforceAvailableModels」且「已忽略」，不會將「已改解析為」的 Default 改道警告誤計為忽略警告，與 sweep 回報的 6 passed／3 passed 邏輯一致。
- `docs/usage.md`、`docs/notes/swe/D-168.md` 僅為文件筆記；`checks.md` 自動檢查：無 crates/ 外可編譯 .rs、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無備份暫存檔、無巢狀重複目錄、無憑證。

判定：PASS。未發現可重現的缺陷；AC-175-16、FR-175-02、OQ-9 皆已達成且有測試證據。

**備註：**
- `docs/notes/swe/D-168.md` commit 紀錄列 `36e33a142` 訊息含「回退 file 層」，與 lead 審查第 4 點（不寫「回退 file 層」）及該筆記第 41 行註記略有出入，僅為文件小錯，不影響程式碼，PASS 不受影響。
- PR 併入 merge main 帶進的 D-331 清理（`docs/qa/D-331.md`、`docs/test-reports/D-331.md`、幾個 `handoff/` 檔刪除，`backlog.md` D-331 行更新），屬主幹內容而非 D-168 本身改動，無需處理。
- 測試通過結果（module_lint `MODULE-LINT OK 1612`、quick_test `check` `QUICK PASS`、6 項／3 項 passed）來自 sweep 完成回報，本 review 僅做靜態邏輯核對，未獨立執行 `cargo test`。
