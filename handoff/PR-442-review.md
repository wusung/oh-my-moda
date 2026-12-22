**Task ID:** PR-442-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-040 的 PR #442（swe 分支 `D-040-swe-20261902`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3e561d4516ca4d40ee4a39e3751fc2de414f496b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-442/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-040 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-040-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-442/PR.diff | 126／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-442/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-442/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3e561d4516ca4d40ee4a39e3751fc2de414f496b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-442-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3e561d4516ca4d40ee4a39e3751fc2de414f496b
**Review：** PASS

D-040 的改動符合任務目標「Windows 建置修正」，unix 上的行為沒有改變。store.rs、setup_token.rs、paste.rs 裡設 0600／0700 權限的程式碼都加上 #[cfg(unix)]，非 unix 改成空函式或直接略過，不影響 unix 路徑。setup_token.rs 在 merge main 後保留了 SA-090 的新實作：termios 不回顯讀取限 unix，非 unix 另寫 crossterm raw mode 版本，同樣不回顯，Enter 結束，結束後一律呼叫 disable_raw_mode；只在 stdin.is_terminal() 時才會呼叫；crossterm 已在 cli 的 Cargo.toml 依賴中。OpenOptions 改成先建 builder，再對 mode(0o600) 加 cfg，unix 上的語意和原本相同。測試方面，pty harness、假 herdr 和假 gh 腳本這幾個檔案整檔加 #![cfg(unix)]（放在 //! 註解之後、任何 item 之前，位置合法）；0600／0700 斷言限 unix，非 unix 仍會檢查檔案存在與內容；symlink 測試限 unix。沒有刪掉既有行為，沒有改 scripts／hooks，也沒有備份檔或巢狀目錄。自動檢查標出的 sa090_setup_token.rs:15 是既有的假測試值 sk-moda-test-credential-not-a-secret，不是真憑證；docs/notes/swe/D-040.md 是本任務的筆記。小差異（不列缺陷）：Windows 版按 Ctrl-C 時清空輸入並回傳空字串，unix 版則是由 SIGINT 中斷程式。Windows 建置最後仍以 CI 的 windows-build job 判定。
