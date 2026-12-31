**Task ID:** PR-1133-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-230 的 PR #1133（swe 分支 `D-230-swe-20262800`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 629a8a2efbac6ab56700e810ba7f1e0d1f51b7e3
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-230 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-230-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/PR.diff | 649／69 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `629a8a2efbac6ab56700e810ba7f1e0d1f51b7e3`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1133-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 629a8a2efbac6ab56700e810ba7f1e0d1f51b7e3
**Review：** PASS

D-230 / PR #1133（head 629a8a2efbac6ab56700e810ba7f1e0d1f51b7e3）：實作符合 REQ-322（經 2026-12-31 PM 裁決覆蓋後的 AC-322-01～07）與合併單驗收條件。三項先前導致 CI FAIL / review agent FAIL 的問題已在此分支修正：(1) sandbox_placeholder/tests.rs 無多餘右括號，config crate --lib 測試可編譯；(2) d230_write_location 模組改為 #[cfg(all(test, unix))]，測試用 #[cfg(unix)]，不再無條件引用 std::os::unix::fs，Windows 組建不受影響；(3) registry 將 /permissions 改為 Local，print_local 新增 /permissions 本機處理（錯誤寫 stderr、Answer 新增 err 欄位），-p "/permissions add ..." 不再在 print_unavailable 早退，會寫入設定檔。

實作重點：writable_settings_path() 收斂為 settings_exists()，沙箱佔位 ommd.json 不再被選為寫入目標；新增 destination::permission_destination()（$OMMD_SETTINGS_FILE 為 opt-out，否則寫專案本機層 .claude/settings.local.json）；/permissions 與 -p 共用 permission_add_remove；add/remove 拒符號連結、新建檔 0600、原地寫入既有檔保留權限、新建本機層檔時透過 after_create 寫入全域 gitignore（不動專案 .claude/settings.json 與 ommd.json）。CLI 整合測試 d230_sandbox_placeholder.rs 已登記 tests/it/main.rs，涵蓋四個驗收情境（佔位 ommd.json、版控 settings.json、OMMD_SETTINGS_FILE、符號連結拒寫），均不送模型。checks.md 自動項目均無發現（無巢狀重複目錄、備份暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 或憑證變動；無資源類／策略面路徑，符合自動合併路徑）。

備註：
- sandbox_placeholder/tests.rs:972 `#[allow(unused_mut)]` 為死屬性；:973 `std::os::unix::fs::symlink` 無 #[cfg(unix)] 門控。目前 CI（windows-build 僅 cargo build 不編測試；ubuntu 測試在 Linux 編譯通過）不受影響，建議與 d230_write_location/tests.rs 保持一致，以免未來以 cargo test 跑 Windows 時編譯失敗。
- FR-322-01 寫「目錄 0700、檔案 0600」，add_rule_to_file 僅 create_dir_all 建立 .claude/，目錄模式受 umask（通常 0755），未強制 0700；檔案 0600 已設定。建議補目錄模式或調整條文。
- usage.md「無專案情況：~/.ommd/settings.json」與 PM 裁決（非 git 情境寫 cwd 的 .claude/settings.local.json）及實作不一致；文件尚未出版，建議對齊，不阻斷。
- 本單標註「暫緩合併：lead 審查不通過（2027-01-01）」為流程標記；技術層面本審查未發現缺陷，建議合併前確認 lead 裁決是否已解除。
