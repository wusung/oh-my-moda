**Task ID:** PR-1133-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-230 的 PR #1133（swe 分支 `D-230-swe-20262800`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 18e17d0f805764bc2ddec6b657c093e1cbcb4173
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-230 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-230-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/PR.diff | 830／77 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `18e17d0f805764bc2ddec6b657c093e1cbcb4173`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1133-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 18e17d0f805764bc2ddec6b657c093e1cbcb4173
**Review：** PASS

判定摘要：D-230（PR #1133，head 18e17d0f805764bc2ddec6b657c093e1cbcb4173）單一任務，全部 4 項缺項修正均已落實，並與 REQ-322（含 2026-12-31 PM 裁決：AC-322-04 改為全域忽略、不改專案 `.gitignore`；AC-322-05 非 git 時寫 cwd 本機層；不要求原子改名；remove 找不到規則提示 `/permissions list`）逐條對齊。未發現可重現的缺陷、未達成的驗收條件、安全或資料遺失問題，亦無與任務無關的改動、巢狀重複目錄、備份暫存檔或衝突標記。

預設寫入目標：`permission_destination()`（`permission_rules/destination.rs`）回傳 `.claude/settings.local.json`（`$OMMD_SETTINGS_FILE` 為 opt-out）；`/permissions add|remove` 已改呼叫 `permission_rules::permission_add_remove`（`slash_commands.rs` `handle_permissions`），不再經舊 `writable_settings_path()` 優先選 `ommd.json`；沙箱佔位檔被 `sandbox_placeholder::settings_exists()`（存在且非佔位）跳過，不會被當寫入目標。

寫入保護：新建 `.claude/` 僅新建時設 0700、既有目錄不改權限；新建設定檔 0600、既有檔原地寫入且權限保留；設定檔或其 `.claude/` 父目錄為符號連結時拒寫，錯誤訊息含「符號連結」。

驗收條件：AC-322-01/02/03（寫入本機層、`ommd.json` 與 `.claude/settings.json` 不變）、AC-322-04（`local_rules/ignore.rs` 僅碰使用者層 `core.excludesFile`，不碰專案 `.gitignore`）、AC-322-05（`trust_unit` 非 git 回 cwd，寫 cwd 本機層）、AC-322-06（`OMMD_SETTINGS_FILE` 寫入指定檔）、AC-322-07（`remove` 只碰 `.claude/settings.local.json`、`ommd.json` 不動、訊息含 `/permissions list`）。新增測試數與 PR 說明相符（config lib `d230_write_location` 7、CLI it `d230_sandbox_placeholder` 10），迴歸測試 `d226`/`d228`/`d229`/`d232`/`d235` 未動。

檔案 hygiene：無重複巢狀目錄、無備份／暫存檔、無衝突標記；未改 `scripts/`、`hooks/`、`.claude/`、`.github/`、`AGENTS.md`；`docs/usage.md` 僅增「`/permissions add|remove` 寫入位置」一節（diff 區間於 463 附近），`docs/usage.md:4889` 的 private-key 疑似憑證為既存內容，本 PR 未觸碰該行。

CI 由平台腳本另行判定（build／test／lint、merge-guard）；本審查未以「測試可能失敗」作為 FAIL 理由。PR 說明本機驗證：`module_lint` OK 1689（baseline 未調高）、`cargo test -p oh-my-moda-config --lib d230_write_location` 7 passed、`cargo test -p oh-my-moda-cli --test it d230_sandbox_placeholder` 10 passed。

備註：
- `D-230.md` 註記「`/statusline Set` 寫入目標同為 `destination::permission_destination()`」與程式碼出入：`handle_statusline` 仍用 `writable_settings_path()`（僅跳過佔位檔，真實 `ommd.json` 仍可能被選）。REQ-322 僅規範 `/permissions`，不以此 FAIL；若 lead 要求同步調整，請另開改動。
- `tests/it/d230_sandbox_placeholder.rs` 的兩個 symlink 測試函式未加 `#[cfg(unix)]`（僅 symlink 建立行門控），Windows 上跑 `cargo test --test it` 會編譯失敗；目前 CI `windows-build` 僅 build 不跑測試、`build-test` 在 ubuntu，不阻合併，列為潛在問題。
- `permission_rules.rs` `#[cfg(unix)]` import 包含未使用的 `PermissionsExt`，僅 rustc/clippy warning 層級，不阻建置。
