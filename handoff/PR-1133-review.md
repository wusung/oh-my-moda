**Task ID:** PR-1133-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-230 的 PR #1133（swe 分支 `D-230-swe-20262800`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** df3859e08a8f70d10b80aedb3da46405c0bc00b7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-230 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-230-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/PR.diff | 677／74 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `df3859e08a8f70d10b80aedb3da46405c0bc00b7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1133-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** df3859e08a8f70d10b80aedb3da46405c0bc00b7
**Review：** PASS

全部改動僅觸及 D-230 / REQ-322 寫入位置與沙箱佔位跳過：`/permissions` 改為 `Local` 並由 `print_local`／`permission_add_remove` 本地處理；寫入目標改為 `destination::permission_destination()`（`$OMMD_SETTINGS_FILE` opt-out，否則專案本機層 `.claude/settings.local.json`）；`writable_settings_path()` 改用 `settings_exists()` 跳過沙箱佔位；新增符號連結拒寫、新建檔 0600、`.claude/` 0700、本機層新建時呼叫 `after_create` 寫全域忽略（不動專案 `.gitignore`，符合 2026-12-31 PM 裁決）；測試已登記並依平台門控（linux / unix），Windows 編譯已修正。

驗收條件對照（REQ-322 AC-322-01～04/07，PM 裁決後版本）：
- AC-322-01：ommd.json 佔位 → 寫 settings.local.json，ommd.json 不變（cli d230 整合測試 1）。
- AC-322-02：無設定檔 → 建立 `.claude/settings.local.json`（0600），不建 omd.json／`.claude/settings.json`（測試 2；unit 0600）。
- AC-322-03：`.claude/settings.json` 真檔 + omd.json 佔位 → 寫 settings.local.json，真檔不變（測試 2）。
- AC-322-04：settings.local.json 為符號連結 → 拒寫，stderr 含「符號連結」，真實檔不變（測試 4；unit add/remove）。
- AC-322-05（裁決：非 git 寫 cwd 本機層）：`permission_destination()` 以 cwd 為基準（permission_rules.rs / destination.rs）。
- AC-322-06：`OMMD_SETTINGS_FILE` → 寫指定檔，cwd 不建 settings.local.json（測試 3）。
- AC-322-07：remove 從 settings.local.json 移除，找不到時提示 `/permissions list`；ommd.json 既有規則不碰（remove_rule_from_file）。

同一 head CI 已綠（合併單記載）：sandbox_placeholder 7 passed（run 53117417527）、d230_write_location 4 passed（run 53117666604）、cli d230 4 passed（run 53117896340）、agent unavailable_commands 1 passed（run 53118225048）、cli unavailable 22 passed（run 53118474457）；module_lint MODULE-LINT OK 1694、baseline 未調高。前述結果已列於合併單，故不以「測試可能失敗」作 FAIL 理由。

未查出明顯正確性 bug、既有行為刪除、與任務無關改動、scripts/hooks 碰觸、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證或衝突標記。

**備註：**
- 合併單「暫緩合併：lead 審查不通過（2027-01-01）」係舊 head 註記；本審查以當前 head df3859e08a（含括號、cfg 門控、`/permissions` → Local 三項修正與 merge main 衝突解決）為準。
- docs/usage.md 說「無專案情境：~/.ommd/settings.json」，惟 2026-12-31 PM 裁決將 AC-322-05 改為「非 git 時寫 cwd 的本機層」，程式碼以 cwd 本機層為準；文件略有出入，屬文件小錯，不影響判定。
- 合併單「未做項目」：after_create 與 `$OMMD_SETTINGS_FILE` 的 `.gitignore` 對照、remove 不存在規則提示測試，係非 CI 阻塞，排入後續加強，不擋本 PR。
- `d230_sandbox_placeholder.rs` 加 `#![cfg(target_os = "linux")]`，僅在 Linux 編譯執行；`d230_write_location` 已 `#[cfg(all(test, unix))]`，跨平台編譯已門控。
