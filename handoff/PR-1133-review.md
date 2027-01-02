**Task ID:** PR-1133-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-230 的 PR #1133（swe 分支 `D-230-swe-20262800`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** df88fded441ae0bad7e652fa488442605a749a7e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-230 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-230-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/PR.diff | 730／77 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `df88fded441ae0bad7e652fa488442605a749a7e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1133-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** df88fded441ae0bad7e652fa488442605a749a7e
**Review：** PASS

本 PR（D-230-swe-20262800，D-230 / REQ-322）僅改動 `/permissions add|remove` 的寫入位置：`-p /permissions` 為 `PrintKind::Unavailable`（registry.rs:62，與樹內一致，`-p` 不寫設定檔）；互動 `/permissions add|remove` 改用 `permission_rules::permission_add_remove()`，目標為 `permission_destination()`（`$OMMD_SETTINGS_FILE` 明確指定時以它為準，否則專案本機層 `.claude/settings.local.json`），不寫版控的 `ommd.json`／`.claude/settings.json`；`writable_settings_path()` 改用 `settings_exists()` 跳過沙箱佔位檔；新建 `.claude/` 目錄時 0700、既存目錄權限不變；新建設定檔 0600、既存檔權限不變；設定檔或 `.claude/` 為符號連結時拒寫；新建本機層檔後呼叫 `local_rules::after_create()` 寫入全域忽略（不改專案 `.gitignore`）；`remove` 找不到規則時回傳含 `/permissions list` 的提示。

REQ-322 各 AC（含 2026-12-31 PM 裁決後版本：全域忽略、非 git/無法定位專案時寫 cwd 本機層、不要求原子寫入、remove 找不到提示 `/permissions list`）皆有對應實作；新增測試（lib：sandbox_placeholder、permission_rules/d230_write_location、permission_rules；cli 整合 d230_sandbox_placeholder）與 sweep 列出的缺項一一對應；unix-only 測試已加 `#[cfg(unix)]`，父模組 `d230_write_location` 以 `#[cfg(all(test, unix))]` 門控，Windows 組建不受影響。

未發現明顯正確性 bug、未刪除既有行為、無與任務無關改動、無衝突標記、無巢狀重複目錄、無備份暫存檔、無憑證（docs/usage.md:4889 為既存 TLS 憑證輪替敘述，非本 PR 引入）。

**備註：**
- docs/notes/swe/D-230.md 記載之 print_local.rs／print_stream.rs 移除 `/permissions` 處理與 registry.rs:62 改為 Unavailable，本 diff 未實作：registry 已是 Unavailable，故 `-p /permissions` 在 `print_unavailable` 結束，不寫設定檔，無實際缺失。
- `add_rule_to_file` 新建檔以 `OpenOptions::mode(0o600)` 建立，仍受 umask 影響；CI 預設 umask 022 時實際為 0600，嚴格 umask 下會小於 0600，列為觀察而非缺陷。
- cli 整合測試 `add_rule_uses_ommd_settings_file` 直接傳入目標路徑呼叫 `add_rule_to_file`，未實際驗證 `OMMD_SETTINGS_FILE` 介入（該行為由 lib 層 `permission_add_remove_ommd_settings_file_writes_custom_not_local` 覆蓋）。
- handoff/D-230-merge-platform.md 的「暫緩合併」係 2027-01-01 舊頭狀態；本次重推已補齊該單列出的 5 類缺項，合併是否解除暫緩由平台依 CI 與本判定處理。
