**Task ID:** D-422
**PR:** #1162 https://github.com/wusung/oh-my-moda/pull/1162
**分支：** D-422-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-422-swe-20262792
**Head：** cfde0bbb95e853ef7946cfffdf57e40d6caeef12
**標題：** 查詢 git 狀態時可立即中斷，並加上逾時
**開立：** task_pr.py 2027-01-01 06:33:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-422
**分支:** D-422-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-422-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-422-swe-20262813.md
**退回檔:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-422-verify-fail.md（原因：與 main 衝突）

## 本次修正與原因

PR #1162 與 main 衝突退回。在 worktree 內 `git merge main` 並解衝突後，同一張 PR 重推（不 rebase）。

- `oh-my-moda/crates/oh-my-moda-agent/src/agent/loop_setup.rs`：保留 D-422 的 `prompt_probe()` 傳入，併入 main 的 `bind_plan_files()` 與 `mut tools`。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：`d422_slow_git` 與 `d378_plans_dir_scope` 並存（字母序）。
- `docs/notes/swe/D-422.md`：補 `## 2027-01-01 swe-20262813` 節，記錄退回項目、根因與教訓。

與本次修正同一個 commit（cfde0bbb95）完成；前述兩個功能 commit（d5c5c1adb8、0a96c71908）維持不變。

## git log --oneline main..HEAD

cfde0bbb95 D-422: 解與 main 的合併衝突，PR #1162 重新可合併
d5c5c1adb8 D-422: 組系統提示的 git 改非同步，可中斷並有逾時
0a96c71908 D-422: 慢 git 擋住中斷的重現測試

## 驗收條件（來自 handoff/D-422-merge-platform.md）

- 查詢 git 狀態時，不再擋住中斷。
- 修正前：大型 repo 或 git 回應很慢時，`-p` 收到 SIGINT、SIGTERM，或互動模式按 `Esc`，都要等 git 結束才有反應，而且沒有逾時。
- 現在：立刻中斷，git 與它啟動的子行程一起停止。
- 分支與工作區狀態合計超過 10 秒沒有結果時，請求照常送出，系統提示寫明 git 狀態無法取得。
- git 正常時，系統提示的內容不變。

本機已執行 `quick_test.py test oh-my-moda-cli d422_`：QUICK PASS，4 項測試通過（run 53048450321）。
