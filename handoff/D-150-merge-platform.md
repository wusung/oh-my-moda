**Task ID:** D-150
**PR:** #1148 https://github.com/wusung/oh-my-moda/pull/1148
**分支：** D-150-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262775
**Head：** 107b89a546d20a5b94fe4b4e5e74dc366b6e8635
**標題：** D-150: 測試行程結束後不留下 ommd 的整合測試
**開立：** task_pr.py 2027-01-01 17:03:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-150
**分支:** D-150-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262775

本次修正與原因：
PR #1148 與 main 衝突（head 23c8ff485e...），GitHub 無法合併（D-150-verify-fail.md：「分支 `D-150-swe-20262775` 的 PR #1148 與 main 衝突（head 23c8ff485e...），GitHub 無法合併」，分類實作缺陷）。
在 worktree 內執行 `git merge main`（不要 rebase／force）解衝突，衝突在 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的 d150 模組宣告：本分支有 `mod d150_killed_runner;`，main 側只有 `// d150` 註解。解衝突後保留本分支新增的 d150_killed_runner（測試行程被強制終止後不得留下 ommd）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-150-swe-20262775 log --oneline main..HEAD`：
107b89a546d Merge branch 'main' into D-150-swe-20262775
e63876bcc7 D-150: 解決與 main 的合併衝突，保留 d150_killed_runner 整合測試模組
23c8ff485e D-150: 測試行程結束後不留下 ommd 的整合測試

與同一 commit 寫入 docs/notes/swe/D-150.md 2027-01-01 swe-20262935 節（退回項目、根因、教訓，引用 D-150-verify-fail.md 原文）。

驗收條件：
- 測試行程被 SIGKILL、正常返回或 panic 後，它啟動的兩個互動模式 ommd 都要結束。
- 對照：主控端沒有設定 FD_CLOEXEC 時，ommd 仍會留著，證明測試能抓到原本的問題。
- 只終止測試自己記下的行程，並比對 pid 與啟動時間。

驗證結果：
- 本機 `quick_test.py check oh-my-moda-cli`：QUICK PASS local 23c8ff485＋未 commit 改動。
- GitHub `quick_test.py test oh-my-moda-cli d150_killed_runner`：QUICK PASS https://github.com/wusung/oh-my-moda/actions/runs/53116064394（test result: ok. 4 passed; 0 failed）。

不合併、不移除 worktree、不直接執行 gh，推進器之後會關本 tab。
