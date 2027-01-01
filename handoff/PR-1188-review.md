**Task ID:** PR-1188-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-350 的 PR #1188（swe 分支 `D-350-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 527059894929cb8eb3a3075b4cb142dbe34e62ae
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1188/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-350 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-350-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1188/PR.diff | 574／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1188/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1188/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `527059894929cb8eb3a3075b4cb142dbe34e62ae`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1188-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 527059894929cb8eb3a3075b4cb142dbe34e62ae
**Review：** PASS

摘要：D-350（PR #1188，單一任務）：新增零相依 crate `oh-my-moda-out`，各 crate 根以 `#[cfg(not(test))] #[macro_use] extern crate oh_my_moda_out;` 覆寫 `print!`/`println!`/`eprint!`/`eprintln!`，只忽略 `BrokenPipe`，其他寫入錯誤仍照標準行為 panic；`#[cfg(test)]` 不掛鉤，測試輸出擷取不受影響。改用 `exit_on_broken_pipe` 的只有 `attach` 跟隨與遠端控制用戶端（讀端關閉則 `exit(0)`、結束碼 0）；`render.rs`、`interactive.rs`、`mcp add`、`mcp login` 的 `flush()` 與 `app.rs` tracing 訂閱者改用 `ignore_broken_pipe`／`log_internal_errors(false)`；未改 `SIGPIPE` 與 panic hook。新增 `tests/it/d350_broken_pipe.rs` 7 項 `d350_` 整合測試（`-p` text/json/stream-json、`--version`、`mcp list`、讀端提早關閉／讀至中段仍完成工作、端點錯誤碼保留、stderr 關閉不影響 stdout），並已在 `tests/it/main.rs` 註冊 `mod d350_broken_pipe;`。與 main 無衝突（merge commit 已建立，兩個 parent）；CI QUICK PASS（run 53072111663）的 7 項測試符合驗收條件「讀端提早關閉不 panic、結束碼與讀端未關閉時相同」。本批未刪除既有行為、無無關改動、無備份/暫存檔、無巢狀重複目錄、未碰 scripts／hooks／.claude／.github／AGENTS.md；docs/usage.md:4867 私密鑰標記為既有，非本批改動。

**備註：**
- `tracing-subscriber::fmt::Builder::log_internal_errors` 與 `CARGO_BIN_EXE_ommd` 等編譯期假設，本端僅執行靜態審查，無法自行編譯確認；以 PR 所載 CI 與平台 merge-guard 判定為準。
- `Env::new()` 建立的目錄未列 `bg`（`OMMD_BACKGROUND_SESSIONS_DIR`），若 CLI 不會自行建立該目錄，`d350_attach_stops_following_when_stdout_closes` 的 `read_dir` 可能失敗；CI 已顯示 PASS，不列為 FAIL，建議平台合併前確認。
- CI 結果（GitHub run 53072111663）本端無法獨立重跑，以 PR 文件與平台腳本為準。
- 本 PR 未引用 REQ 編號，無需對照需求驗收條文。
