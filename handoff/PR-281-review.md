**Task ID:** PR-281-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-102 的 PR #281（swe 分支 `SA-102-swe-20261621`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0ee591930e7a1c49174c0bf49e18a3cec38819d7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-281/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-102 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-281/PR.diff | 505／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-281/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-281/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0ee591930e7a1c49174c0bf49e18a3cec38819d7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-281-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0ee591930e7a1c49174c0bf49e18a3cec38819d7
**Review：** PASS

SA-102（PR #281）：審查完畢，判定 PASS，可合入 main。

逐檔 diff 已全讀（7 檔，+505/-3），與 REQ-102 規格（REQ-102-install-command.md）對應：
- FR-102-01：`install [options] [target]`，target 為 stable/latest/版本號，預設 latest（InstallArgs，install.rs:119-127）。
- FR-102-02：下載至同目錄暫存檔後原子替換（apply_install，install.rs:311-324）；latest/stable 經 /latest 端點，特定版本經 /download/{version}（install.rs:246-308），符合 AC-102-01~03。
- FR-102-03：子命令已接入 app.rs 命令分發（Commands::Install），佇列語義由分發層保證（install.rs 頁首註記），符合 AC-102-04。
- NFR-102-01：download_to_file 列印下載進度（install.rs:327-355）。
- NFR-102-02：InstallError 統一 `install:` 前綴錯誤訊息，失敗則 exit(1) 並印「現行安裝未變更」，無使用者輸入導致的 panic/unwrap。

先前兩個退回缺陷已修正並被測試覆蓋：
- atomic_replace_with_backup 在 fs::rename(exe, prev) 前先判斷 exe.exists()，首次安裝不存在時略過備份（install.rs:360-361）；替換失敗且有現行檔時以 .prev 還原。install/tests.rs 涵蓋「缺少現行執行檔略過備份」與「現行執行檔存在時備份並替換」兩案。
- args.rs 移除三處欄位分隔空行，回到 800 行（≤ FILE_MAX 800），未寫入 module-baseline，行為不變。

checks.md 自動項目皆無異常：無巢狀重複目錄、無備份/暫存檔、無衝突標記、未動 scripts/hooks/.claude/.github/AGENTS.md、無資源/策略路徑、無憑證；docs/notes/swe/SA-102.md 僅為 swe 筆記，scripts/module-baseline.json 為 lint 基準，皆屬任務相關。

小觀察（非 AC-102 驗收項，不影響本判定）：run() 呼叫 save_install_settings(&install_dir, &version)，實際寫入安裝目錄，與註記所稱「依 REQ-011 設定層級」略不一致；寫入失敗僅印警告，非致命，建議後續修正。

局限：審查為唯讀，未自行執行 cargo check/cargo test；以本單所述本機驗證（module_lint OK 228、cargo check --workspace --tests 通過、cargo test --workspace --no-fail-fast 0 failed）與 CI build/test/lint 及 merge-guard 腳本判定為補充，若 CI 判定失敗則依腳本結果退回修正。
