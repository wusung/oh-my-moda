**Task ID:** PR-898-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-114 的 PR #898（swe 分支 `D-114-swe-20262516`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2cf96d67eef537f7b326f73fa69f37fad45ecee4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-898/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-114 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-114-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-898/PR.diff | 180／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-898/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-898/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2cf96d67eef537f7b326f73fa69f37fad45ecee4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-898-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2cf96d67eef537f7b326f73fa69f37fad45ecee4
**Review：** PASS

REQ 編號：REQ-293（PM 已採用），D-114 負責 FR-293-01～12／14／16～18 與 AC-293-01～11／13～29；本次三項驗收條件均在任務範圍內（REQ-293:212/239/156）。
D-114：三項驗收條件均有對應測試，且 diff 與 REQ-293 一致。AC-293-01：`crates/oh-my-moda-cli/tests/d114_dialog.rs` 的 `ac01_empty_folder_asks_and_defaults_to_no` 將 `--dangerously-skip-permissions` 加入參數陣列，驗證空未信任資料夾啟動互動模式時仍顯示「Trust this folder?」、預設為 No 並以結束碼 1 結束。AC-293-23：`crates/oh-my-moda-cli/tests/d114_background.rs` 新增 `ac23_attach_after_rename_back_reasks`，驗證 attach 以目前資料夾重新判定信任，選 Enter（預設 No）後結束碼 1，trust.folder 保持 `other`，不回指已改回原名的資料夾。FR-293-11：`crates/oh-my-moda-agent/src/repo_git.rs` 的 `runs_programs` 不再使用 `restricted()`，改以純 `git` 查詢並帶 `GIT_ALLOW_PROTOCOL=none`、`GIT_NO_LAZY_FETCH=1`，`PROGRAM_KEYS` 僅保留會執行外部程式的設定鍵（`log.showSignature` 已移除）；`repo_git/tests.rs` 新增 `submodule_ignore_none_does_not_override_pointers`、`untrusted_diff_still_shows_submodule_pointer_changes`、`d114_git_matrix`，覆蓋 submodule 指標遮蔽參數與程式設定鍵矩陣。五個改動檔案皆與任務相關，無 scripts／hooks／.claude／.github／AGENTS.md 變動，無備份暫存檔、巢狀重複目錄、憑證或合併衝突標記。

**備註：**
- 合併單宣稱 `cargo test -p oh-my-moda-agent --lib repo_git::tests::untrusted_diff_still_shows_submodule_pointer_changes：pass`，但 `docs/notes/swe/D-114.md` 記錄 `cargo test -p oh-my-moda-agent --lib repo_git` 為「10 通過，1 失敗」，該失敗歸為「環境阻擋 `file` 協定，與基線相同，非本項造成」，兩文件說明不一。本人未執行測試，無法判定孰為是；CI 新失敗的根因（`git submodule add` 之前未設 `GIT_ALLOW_PROTOCOL=file`）已由本 diff 的測試順序修正。列為環境／既存問題，不列為 FAIL，CI 通過由合併腳本另行判定。
