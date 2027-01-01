**Task ID:** PR-1153-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-418 的 PR #1153（swe 分支 `D-418-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** dda39b3bf7dbde249e9b6a0405a37a3abeb0f1c9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-418 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-418-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/PR.diff | 316／446 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `dda39b3bf7dbde249e9b6a0405a37a3abeb0f1c9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1153-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** dda39b3bf7dbde249e9b6a0405a37a3abeb0f1c9
**Review：** PASS

D-418（PR #1153）：外掛 SKILL.md 宣告的 install 命令不再執行，改在 stderr 列出跳脫後的命令文字，安裝／update 照常完成且結束碼不變；`--json` 的 `commandPrinted`、`commandFailed` 保留並固定為 `false`。程式碼刪除 `install.rs` 的 `run_each_install_command`/`run_install_command`/`warn_failed_commands`/`Fetched::install`/`INSTALL_COMMAND_TIMEOUT_SECS` 與 `install/tests.rs`，新增 `report_install_commands`，`archive.rs`/`git_install.rs`/`update/git.rs` 呼叫點同步改為 `Fetched::new`/`report_install_commands`；測試方面刪除僅測執行點的既有測試（d116/d145/d266/d276/install/tests.rs 相關測試、d330 的外掛安裝段落），d329/d276 的安裝紀錄損壞測試改由下載期間存檔模擬（`stub.write_on_get`），並新增 `d418_plugin_install_command.rs` 並註冊於 `tests/it/main.rs`，涵蓋目錄/zip/git 安裝、update、--json 單一物件與兩欄固定 false、無 install 欄位不提示、控制字元跳脫與標記檔不建立。`docs/usage.md` 已依 v0.12.0 更新相關說明；`docs/notes/swe/D-418.md` 新增 sweep 筆記。diff 內部無殘留引用（worktree 最終狀態 grep 乾淨），crates/ 淨刪 442 行已在 PR 說明首行寫「大量刪除」理由，符合 merge-guard 要求；merge-platform 記錄 lint 與 d418_ 測試於前述 head 已通過，本 head 僅補 sweep 筆記不改程式碼，故不以「測試會失敗」作為 FAIL 理由（建置／測試／Lint 由腳本另行判定）。

**備註：**
- docs/usage.md:4867 的「private-key」出現在 mTLS 環境變數說明（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE），非本 PR 改動 hunks（本 PR 改 ~716-727 與 5361-558 區段），亦非實際憑證，屬既存項，不列入缺陷。
- REQ-121 文件內 FR-121-02/03 舊條文（命令向 stderr 寫入或非零結束碼則欄位為 true）與 D-418 修訂後「兩欄固定 false」的文字未同步，屬需求文件內的文字落差，非本 PR 缺陷；本 PR 實作符合修訂後描述與驗收（標記檔不存在、stderr 有提示、結束碼 0；無命令版升有命令版的 update 亦已測試）。
- PR 說明首行已寫「大量刪除：移除執行外掛 install 命令的程式，以及只測這個執行點的既有測試」，符合 crates/ 淨刪超過 150 行的說明要求。
