**Task ID:** PR-1133-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-230 的 PR #1133（swe 分支 `D-230-swe-20262800`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 057c703291785a7c1bdb102fb5c9c9c23a620739
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-230 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-230-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/PR.diff | 941／80 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `057c703291785a7c1bdb102fb5c9c9c23a620739`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1133-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 057c703291785a7c1bdb102fb5c9c9c23a620739
**Review：** FAIL
- D-230｜實作缺陷｜oh-my-moda/crates/oh-my-moda-config/src/permission_rules/destination.rs:986 呼叫 `dirs::home_dir()`，但該檔未匯入 `dirs`（`use` 僅有 `std::path::PathBuf`、`crate::env::lookup_env`、`crate::local_rules::settings_path`、`crate::sandbox_placeholder::settings_exists`、`super::{AddOutcome, RuleList, add_rule_to_file, remove_rule_from_file}`），`cargo build -p oh-my-moda-config` 會以「unresolved import `dirs`」失敗，config crate lib 測試與 CLI `d230_sandbox_placeholder` 整合測試皆無法編譯，CI 無法綠燈。修正：補上 `use dirs;`（或 `use dirs::home_dir;`），並以 `cargo check --tests` 驗證後再重推。

本單唯一任務 D-230 不通過；其餘 REQ-322 行為已核對（預設寫 `.claude/settings.local.json`、`$OMMD_SETTINGS_FILE` opt-out、新檔 0600、既有檔權限不變、符號連結與 `.claude/` 目錄連結拒寫、after_create 僅本機層呼叫並寫入全域忽略而不改專案 `.gitignore`、非 git 環境寫 cwd 本機層、忽略警告經 `AddOutcome::Added { ignore_warning }` 帶回使用者訊息），與驗收條件 AC-322-01～07（PM 裁決版）相符；diff 內無與任務無關的改動、備份／暫存檔、巢狀重複目錄、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 改動，亦無新增憑證。

**備註：**
- `permission_rules.rs` 外層 `#[cfg(unix)] use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};` 中 `OpenOptionsExt` 在模組層級未再直接使用（函數內區塊重新匯入），可能觸發 `unused_imports` 警告，非編譯錯誤。
- CLI 整合測試 `writable_settings_path_skips_placeholder` 未切換行程 cwd 至暫存目錄，`writable_settings_path()` 斷言未真正驗證「跳過沙箱佔位檔」，測試覆蓋較弱，不構成編譯或行為缺陷。
