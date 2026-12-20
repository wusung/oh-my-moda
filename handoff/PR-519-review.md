**Task ID:** PR-519-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-074 的 PR #519（swe 分支 `SA-074-swe-20262019`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 928d14ebce467fbb35fc73fb71512e08db8123cf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-519/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-074 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-519/PR.diff | 365／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-519/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-519/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `928d14ebce467fbb35fc73fb71512e08db8123cf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-519-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 928d14ebce467fbb35fc73fb71512e08db8123cf
**Review：** PASS

SA-074（REQ-016）：AC-016-01 由 `interactive.rs` `read_stdin_units` 移除 `args_run` 只回顯分支達成，初始 prompt 一律送模型；`tests/sa074_run_loop.rs` 以 pty＋計數 mock 驗證請求數 1、`ECHO[sa074ping]`、exit 後 rc 0。FR-016-03 由新增 `prompt_sigint.rs` 達成：僅在 TTY 提示列讀取期間以 sigaction 接管 SIGINT、Drop 還原舊處置；handler 只用 write／dup2／_exit（async-signal-safe）；第二次 dup2 /dev/null 到 stdin，`read_until` 對 EINTR 重試後讀到 EOF，走正常結束路徑 rc 0；提示列為 canonical mode，換掉 stdin 不影響 termios 還原。AC-016-02：`--print` 非 run 路徑未改。`scripts/module-baseline.json` 只把 interactive_loop 行數 238→237，對應刪除一個參數行，屬本任務必要連動。docs/notes/swe/SA-074.md 為 swe 筆記。無備份檔、巢狀目錄、憑證、crates 外 .rs。非阻擋觀察：(1) Ctrl+C 接管套用於所有互動提示列（不限 `--run`），提示列 Ctrl+C 由原本 rc 130 改為「提示→第二次 rc 0」，符合對標 CC，既有 sa118 只測 turn 期間 SIGINT 不受影響；(2) `reset()` 只在 `NextLine::Line` 呼叫，第一次 Ctrl+C 後若得到 `Skip` 計數不歸零，下一次 Ctrl+C 即結束，影響輕微。CI build-test 18 項與 scripts-e2e 失敗由腳本另判，PR 說明已列為 main 既有紅燈（依賴 PR #513）。
