**Task ID:** MAIN-CI-fail-9cec8b431ff5
**標題：** main 的測試編譯失敗：`read_managed` 測試呼叫少一個參數（擋所有以新 main 為基底的 PR）
**From:** lead
**To:** D-183 的 swe（分頁 swe-20262291，等測試期間插入；D-183 的背景測試不要中斷）
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-9cec8b431ff5-swe-20262301（分支 `MAIN-CI-fail-9cec8b431ff5-swe-20262301`，已由 main 建好）。分支用另一個編號，是為了避免推進器在 PR 開出後關掉 D-183 的分頁。

**Background（lead 已查證）：**
- 來源單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-183-main-build-broken-lead.md 。main CI run 51217515309（9cec8b431）的 build-test 失敗。
- `oh-my-moda-config/src/settings/layer_merge.rs:263` 的 `read_managed` 自 #643 起有三個參數；`layer_merge/model_origins/tests.rs:95`（#644 新增）仍傳兩個。
- `git grep 'read_managed('` 查過 main，其他呼叫都已是三個參數。

**Steps：**
1. 用 Edit 把第 95 行改為 `read_managed(&managed, false, &mut Vec::new())`，貼 `git diff`。
2. 不需本機編譯，不要為此排隊；由 PR 的 CI 判定。
3. 用 Bash commit（訊息以 `MAIN-CI-fail-9cec8b431ff5: ` 開頭，不用 -c user.name／email），在本單 Reply 寫 commit，再於該 worktree 內執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-9cec8b431ff5 --title "MAIN-CI-fail-9cec8b431ff5: read_managed 測試補第三個參數" --body-file -`，stdin 餵 PR 說明。最後一行須為 `TASKPR OPEN`。
4. 回到 D-183。以 `--exclude oh-my-moda-config` 驗證可以接受；這項修正合入 main 後，D-183 併一次 main，只補跑 `cargo test -p oh-my-moda-config`，再開 PR。

**限制：** 只改這一行；不改產品碼、不合併、不直接執行 gh、不移除 worktree。

## Reply

**完成（swe-20262291，2026-12-23）：** commit `7c357ac2d`，只改 `model_origins/tests.rs` 第 95 行。依本單未在本機編譯，由 PR CI 判定。
