**Task ID:** PR-486-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-096 的 PR #486（swe 分支 `SA-096-swe-20261949`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 03efed610182b7dd347d17decf0aca26ff1b3e68
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-486/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-096 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-486/PR.diff | 1099／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-486/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-486/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `03efed610182b7dd347d17decf0aca26ff1b3e68`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-486-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 03efed610182b7dd347d17decf0aca26ff1b3e68
**Review：** PASS

SA-096 已對照 REQ-076 AC-01～06 逐條核對。`statusline/exec.rs` 用 `sh -c` 執行，JSON 經 stdin 傳入，每次注入 `COLUMNS`／`LINES`；以 `process_group(0)` 建立行程群組，逾時 5 秒或被取消時對整個群組送 SIGKILL；stdout 只保留前 64KB，超出部分讀出後丟棄；stderr 只寫 debug log。`worker.rs` 做 300ms debounce，取最早的到期時間合併；會話開始與 `command` 變更立即執行，新事件經 `try_recv` 取消執行中的腳本，`refreshInterval` 從上次開始執行起計時。`sanitize.rs` 只放行純數字參數的 SGR 與本體不含控制字元的 OSC 8，其餘 CSI／OSC／ESC、C0（`\n` 除外）、C1、DEL 一律移除，未結束的 OSC 吞到行尾。`payload.rs` 帶齊 AC-02 要求的 5 個欄位，`remaining_percentage` 已先以 `min(100)` 夾住，不會下溢。`display.rs` 就地改寫的列位移是 `reserved+1`，與 `repl_bottom_prompt`「狀態列→分隔線→提示列」的實際順序一致。

`settings.rs` 補上 `section!("statusLine")`，修正 parse 從未讀取此區段的既有缺陷；刪掉的一列空行用來維持行數基準，不改變行為。args.rs 加 `#[command(name = "statusline")]`，修正 AC-06 子命令被命名成 `status-line` 的問題。interactive.rs 用 `statusline::init` 那一行取代一列註解，`BashTool` 註冊沒有改變。`libc`／`console`／`crossterm`／`uuid`／`tempfile` 都已列在 cli 的 Cargo.toml。沒有改 scripts／hooks，沒有備份檔、巢狀目錄或憑證；crates/ 以外只有 `docs/notes/swe/SA-096.md` 筆記，與任務相關。

以下觀察不擋合併，留給後續處理。第一，腳本把背景子行程留著並以 exit 0 結束時（如 `sleep 30 & echo x`），worker 會等 stdout 到逾時，之後輸出為空，而且該子行程不會被終止。第二，`before_prompt` 每次顯示提示框都重新呼叫 `Settings::load()` 讀檔。第三，rate-limit `resets_at`、cache `expires_at` 觸發，以及 vim／permission mode 的專屬觸發都沒有實作；PR 已在未做項目說明，不在 AC 範圍。
