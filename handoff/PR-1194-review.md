**Task ID:** PR-1194-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-445 的 PR #1194（swe 分支 `D-445-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0621133aa3b893302f165d5544c81b3967237a5f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1194/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-445 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-445-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1194/PR.diff | 151／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1194/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1194/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0621133aa3b893302f165d5544c81b3967237a5f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1194-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0621133aa3b893302f165d5544c81b3967237a5f
**Review：** PASS

判定摘要：PR #1194（D-445-swe-20262796，head 0621133aa3b893302f165d5544c81b3967237a5f）共 6 檔 +151/−5，已全部讀完；diff 背景與工作樹 main 的 install.rs 可對齊套用（評核以 PR.diff 為準）。

入口拒絕符合驗收條件：`oh-my-moda/crates/oh-my-moda-cli/src/commands/plugin/install.rs` 新增 `reject_parent_dir_source()`，於 `run()` 入口、任何 clone／下載／搬檔／寫 registry 之前執行；`Path::new(&plugin).components().last()` 為 `Some(Component::ParentDir)` 時印 `Error: PLG_INSTALL_NAME …` 至 stderr、結束碼 1、`exit(1)`。`..`、`a/..`、`../..`、`../` 均命中；`.`、`./x`、`../x` 最後一段為 CurDir／Normal，不拒絕，維持現行（SA-063 相依的 `.` 用法不受影響）。

整合測試符合驗收條件：新增 `oh-my-moda/crates/oh-my-moda-cli/tests/it/d445_plugin_install_dotdot.rs` 2 項（拒絕四種 `..` 規格：rc=1、stderr 含 PLG_INSTALL_NAME、registry 不變；對照 `.`、`a`、`../x`、`./x` 安裝成功並登記 registry），已依字母序註冊於 `tests/it/main.rs`（d420 之後、doctor 之前），與 d420 並存，符合「整合測試 d445_：2 項通過」。

文件與雜項：`docs/usage.md` 同步更新安裝來源路徑說明；`docs/notes/swe/D-445.md` 補筆記。無合併衝突標記、無備份暫存檔、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無 crates/ 外不可編譯的 .rs、無憑證寫入（自動檢查標記的 docs/usage.md:4876 為既存內容，不在此 diff 內）。`oh-my-moda/crates/oh-my-moda-mcp/tests/it/sa359_mcp_retry.rs` 壁鐘上限放寬僅針對 CI 併行環境 flaky，保留重試次數斷言，屬本 PR 宣佈的「CI flaky 修正」範圍內改動，非可重現行為缺陷；CI build／test／lint 與 merge-guard 由平台腳本另判，不列為 FAIL。

**備註：**
- sa359_mcp_retry.rs 與 D-445 功能無關，但已列於本 PR「衝突重推＋CI flaky 修正」範圍內；視為宣佈過的範圍內改動，不列為 FAIL。如平台要求拆出 CI flaky 修正，可另立 PR。
- merge-platform 交付物寫測試路徑為 `oh-my-moda/tests/it/d445_plugin_install_dotdot.rs`，實際 diff 與 files.txt 路徑為 `oh-my-moda/crates/oh-my-moda-cli/tests/it/d445_plugin_install_dotdot.rs`，以 diff 為準，文件筆記筆誤，不影響判定。
- docs/usage.md:4876（private-key）係自動檢查列出的既存疑似憑證，非本 PR 改動，不列為本單 FAIL，後續由安全流程單独處理。
