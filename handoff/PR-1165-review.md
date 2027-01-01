**Task ID:** PR-1165-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-405 的 PR #1165（swe 分支 `D-405-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5fd63c12ea4de3ba88ac4f43fa18f840609be7e8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-405 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-405-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/PR.diff | 386／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1165/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5fd63c12ea4de3ba88ac4f43fa18f840609be7e8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1165-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5fd63c12ea4de3ba88ac4f43fa18f840609be7e8
**Review：** PASS

D-405（PR #1165）五項驗收條件均達成：
- 帶 `if` 的 hook 不能核准：PreToolUse 的 `allow`/`approve` 經 `withhold_approval()` 改為 `Unset`（`oh-my-moda-hooks/src/hook/decision.rs`），`PermissionRequest` 的核准與其中的 `updatedInput` 不採用（`hook/permission_request.rs`）；程式碼共用執行路徑，故適用設定檔、外掛、代理 frontmatter 與 HTTP hook（測試 `d405_hook_if.rs` 分別覆蓋）。
- `updatedInput` 仍會改寫並由一般權限流程重新判定（`withhold_approval` 只改 `decision`，不碰 `updated_input`；測試 `a_rewritten_command_is_judged_by_the_normal_rules`）。
- 拒絕、詢問、結束碼 2 不受影響（`withhold_approval` 僅處理 `Allow`）。
- 設定檔中每檔案、每事件警告一次，內容不含條件與命令（`settings/hook_command.rs` `condition_warnings`，經 `hook_policy.rs` 逐檔輸出；測試 `the_settings_warning_names_the_event_and_file_only_once` 並驗證不洩漏條件內容）。
- 新增測試 7 項、CI run 53069519095 QUICK PASS（10 項通過）；worktree 已 `git merge main` 解衝突，`tests/it/main.rs` 依字母序註冊 `mod d405_hook_if`。

REQ 關聯：`REQ-004-hooks.md`「hook 的 `if`（D-405）」第 319 行已說明本步僅做「不能核准」，matcher 評估不在此步，實作未越界；`docs/usage.md` 已同步說明無 `if` 核准能力。

無與任務無關的改動、無衝突標記、無備份／暫存檔、無 crates/ 外的 `.rs`、無新增憑證（`docs/usage.md:4865` private-key 為既存行，本 PR 未觸碰）。

**備註：**
- `docs/notes/swe/D-405.md` 記載的「已知」：另一個不帶 `if` 的 hook 回 `allow` 時，帶 `if` 的 hook 的改寫會隨之核准，為多 hook 合併的既有行與已知限制，非本 PR 缺陷。
- `main.rs` 除 `mod d405_hook_if` 外尚加入多行 `// dNNN`／`// saNNN` 錨點，屬 `TESTLIST-anchors` 測試清單整理，與本任務無衝突。
