# Task ID: FIX-instance-test-real-herdr（新分支 FIX-instance-test-real-herdr-swe-20261790，從最新 main 重開分支）
**From:** lead（wD:pT）
**To:** swe（新分支 FIX-instance-test-real-herdr-swe-20261790）
**Background:** 2026-12-19 08:30:51 真的 herdr 被開了一個 tab，label `swe-123`（wD:t1XM），cwd 在主 tree，裡面跑閒置的 moda。這個 label 是測試 fixture：`crates/oh-my-moda-cli/tests/instance.rs:114` 與 `src/instance/tests.rs:50` 的 `start_instance("swe-123")`。某次 cargo test 沒用到假 herdr，直接呼叫 PATH 上的真 herdr，tab 佔 swe 名額並被推進器上報；coordinator 已關閉該 tab。D-004 先前亦發生同類問題（swe-999 tab，e5cc96a80 stopgap）。FIX-instance-test-race 改成每個 process 各自目錄後，又再次發生。
**分支／worktree：** FIX-instance-test-real-herdr-swe-20261790 ／ /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790（HEAD 71d6429e2 最新 main）
**需求：** 測試一律不得呼叫真 herdr。修法採「instance 模組注入 herdr 執行檔路徑」：`crates/oh-my-moda-cli/src/instance.rs` 優先讀環境變數 `OMMD_HERDR_CMD`，未設則預設 `Command::new("herdr")`；兩個測試檔（`tests/instance.rs`、`src/instance/tests.rs`）直接設 `OMMD_HERDR_CMD` 為假 herdr 絕對路徑，不修改 PATH。
**Acceptance Criteria:** 在 herdr pane 內跑 `cargo nextest run -p oh-my-moda-cli instance` 兩次，`herdr tab list` 都不會出現 swe-123、swe-999 等測試 label。
**範圍規則：** 只修本任務的問題；不改非測試程式碼（除 instance.rs 的 herdr 注入外）；不刪除 /tmp 與已累積舊目錄（由 coordinator 請使用者核准後執行）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數（Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`）。
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790/oh-my-moda/docs/notes/swe/FIX-instance-test-real-herdr.md（有就讀；本檔不存在則視為首次派工，無筆記）。
3. 在 `crates/oh-my-moda-cli/src/instance.rs` 加入 `herdr_cmd()`：優先讀 `env::var("OMMD_HERDR_CMD")`，未設則 `Command::new("herdr")`；所有 `Command::new("herdr")` 替換為 `herdr_cmd()`（一個功能一個檔，維持現有檔結構，不新增檔）。
4. 在 `crates/oh-my-moda-cli/src/instance/tests.rs` 與 `crates/oh-my-moda-cli/tests/instance.rs`：`install_fake_herdr()` 改為設 `OMMD_HERDR_CMD` 為假 herdr 絕對路徑，不呼叫 `env::set_var("PATH", ...)`。一個功能一個檔，測試放子模組檔，main.rs／lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、inline tests ≤30 行，以 scripts/py/module_lint.py 驗證。
5. 在 /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790/oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`，貼最後的 test result 行；有失敗先修到通過。
6. 在 herdr pane 內跑 `cargo nextest run -p oh-my-moda-cli instance` 兩次，確認 `herdr tab list` 不會出現 swe-123、swe-999 等測試 label。
7. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790 commit -m "FIX-instance-test-real-herdr: <修正說明>"`（訊息必含 Task ID；若有 docs/notes/swe/FIX-instance-test-real-herdr.md 筆記，與修正同一個 commit）。
8. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open FIX-instance-test-real-herdr --title "FIX-instance-test-real-herdr: 測試不得呼叫真 herdr，注入 herdr 執行檔路徑" --body-file -`（stdin 餵 PR 說明；Task ID、分支 FIX-instance-test-real-herdr-swe-20261790、worktree、本次修正與原因、`git -C ... log --oneline main..HEAD`、驗收條件）。看最後一行 TASKPR OPEN。
9. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；不送 coordinator。所有檔案改動用 Claude Code Edit／Write（新檔 Write、改既有檔先 Read 再 Edit，old_string 從 Read 輸出逐字複製）。
