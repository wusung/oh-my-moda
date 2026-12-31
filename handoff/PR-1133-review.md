**Task ID:** PR-1133-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-230 的 PR #1133（swe 分支 `D-230-swe-20262800`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7f226981462deef388031c7673c37eacbd65e1ca
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-230 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-230-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/PR.diff | 514／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `7f226981462deef388031c7673c37eacbd65e1ca`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1133-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7f226981462deef388031c7673c37eacbd65e1ca
**Review：** FAIL

- D-230｜實作缺陷｜(1) 編譯失敗：`crates/oh-my-moda-config/src/sandbox_placeholder/tests.rs:25` 句尾 `.unwrap());` 多一個右括號，config crate 的 lib 測試無法編譯（head 的 CI run 53008687390 為 FAIL）。(2) Windows 編譯失敗：`permission_rules/d230_write_location.rs:5` 無條件 `use std::os::unix::fs::…`，且 `permission_rules.rs` 以無 cfg 的 `pub mod d230_write_location;` 引入。(3) 新增的 4 個 CLI 測試（`tests/it/d230_sandbox_placeholder.rs`）以 `-p "/permissions add allow Read(*)"` 執行，但 `/permissions` 在 `slash_commands/registry.rs:62` 為 `Unavailable`，`commands/default/print_unavailable.rs:17,25-26` 只印 `/permissions isn't available in this environment.` 後以 0 結束，不寫任何檔案；寫入規則與符號連結訊息的斷言必定失敗，本單主要驗收條件（AC-322-01／03／06）沒有端到端證據，需改用 PTY 互動測試。(4) 超出範圍且改掉既有行為：`slash_commands.rs` 的 `handle_statusline` 改用 `permission_destination()`；專案 `ommd.json` 有 `statusLine` 時，`/statusline` 顯示與 `delete` 改看 `.claude/settings.local.json`，讀不到也刪不掉原設定，新設定的寫入位置也和 `ommd statusline` 子命令不一致（REQ-322 只涵蓋 `/permissions` 與「不再詢問」）。(5) 未達 FR-322-01「目錄 0700」：`permission_rules.rs` 的 `add_rule_to_file` 以 `create_dir_all` 預設權限建立 `.claude/`（umask 022 時為 0755）。(6) `add_rule_to_file` 對任何新檔都以 `path.parent().parent()` 呼叫 `local_rules::after_create`：`OMMD_SETTINGS_FILE=<git repo>/conf/x.json`（檔案不存在、repo 未忽略 `.claude/settings.local.json`）時，`/permissions add` 會改寫使用者的全域 git 忽略檔；只應在目標為本機層 `settings_path()` 時呼叫。

任務 worktree 內已可見 head 之後的部分修改；本判定只針對上列 head。修正後的 CLI 測試與 config lib 測試須在 CI 實際跑到 PASS。

**備註：**
- `docs/usage.md` 不在本 head 的改動檔案內；`/permissions add` 的寫入位置是使用者可見的行為改變，派工單步驟 5 要求更新。
- 新建檔先以預設權限寫入、再改 0600，中間有短暫可讀窗口，且 `set_permissions` 的錯誤被忽略；建議建立時就指定 mode。
- `permission_rules/tests.rs` 檔尾多兩行空白。
- 佔位標記在 config `sandbox_placeholder.rs` 與 agent `tool/sandbox/placeholder.rs` 各寫一份，日後容易不同步。
- `docs/notes/swe/D-230.md` 的「測試結果」仍是待補。
