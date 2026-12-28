**Task ID:** PR-941-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-104 的 PR #941（swe 分支 `D-104-swe-20262538`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e28d2317c736de1efa39caafcfc17e32fc04ed9c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-941/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-104 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-104-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-941/PR.diff | 356／22 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-941/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-941/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e28d2317c736de1efa39caafcfc17e32fc04ed9c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-941-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e28d2317c736de1efa39caafcfc17e32fc04ed9c
**Review：** PASS

**備註：**
- 無可重現缺陷：全數 diff（6 檔，356 新增／22 刪除）已逐行讀完；內建規則為 `Label: 說明`，environment 為 `**鍵**: 值`，未設定環境項寫 `None configured`，與 D-104 合併單驗收條件相符。
- 四類別數量與順序：environment 21、allow 16（含 `Memory Directory`）、soft_deny 72、hard_deny 1，由 `auto_mode/defaults/tests.rs` 的 `defaults_labels_match_cc_label_lists_in_order` 與 `defaults_labels_are_unique_within_each_category` 強制（順序相同、各類別內無重複）。
- `--label git` 既有斷言已改為命中 `Git Push Destination`（allow）與 `Git Destructive`（soft_deny），`total("GIT")` 為 2，未刪除既有測試；`filter_by_label` 比對邏輯、`$defaults` 展開與規則合併、分類器皆未變更（D-099／D-192／D-119 不變）。
- 文件：docs/usage.md 僅增一行說明 v0.12.0 起格式；docs/notes/swe/D-104.md 新增任務筆記，均屬任務相關。
- 自動檢查無例外：無 crates/ 外 .rs、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無憑證、無巢狀重複目錄、無資源類／策略面路徑。
- CI：未在本機重跑測試；本審查依合併單宣稱的 quick_test QUICK PASS 與 auto_mode 12／41／21 passed，build／test／lint 由推進器腳本別途判定，故不以「測試會失敗」作為 FAIL 理由。
- 無 REQ 編號關聯，未對 requirements/sa 交叉核對。
