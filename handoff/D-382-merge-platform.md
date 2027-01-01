**Task ID:** D-382
**PR:** #1164 https://github.com/wusung/oh-my-moda/pull/1164
**分支：** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**Head：** ff20e5d73eb0dd8e59e4013c40547ea6bf57f22b
**標題：** ommd 自己執行的 git 不執行 repo 設定的程式
**開立：** task_pr.py 2027-01-01 08:21:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-382
**分支:** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775

本次修正：CI lint job=lint 退回（run 53051497201）。本地重現 callsite_lint FAIL：`oh-my-moda/crates/oh-my-moda-agent/src/repo_git.rs` 有 4 處 `sensitive_command("git")`（D-385 新增 `runs_programs` 僅讀 repo 設定偵測可執行鍵），`scripts/callsites.json` 僅登記 3，數量不符擋下 PR。

修正：
- scripts/callsites.json：agent/repo_git.rs 由 3 改 4，並補理由「第 4 處為 D-385 runs_programs，僅讀 repo 設定偵測可執行鍵，不執行使用者命令（D-385）」
- docs/notes/swe/D-382.md：補 2027-01-01 swe-20262833 結果／根因／教訓

與 main 已 `git merge main` 解衝突，head 與 main 可合併。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775 log --oneline main..HEAD`：
ff20e5d73e Merge branch 'main' into D-382-swe-20262775
4c768afd3e D-382: 修正 CI lint callsite 數量不符（repo_git.rs 新增 runs_programs 啟動呼叫未登記 callsites.json），補 sign 筆記

驗收條件：callsite-lint PASS、module_lint PASS（--base 通過）、bash -n 486 檔失敗 0、shellcheck error 0、doc-refs PASS、d385_hooks QUICK PASS（4 項）、d382_fsmonitor QUICK PASS（5 項）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
