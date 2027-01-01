**Task ID:** D-382
**PR:** #1164 https://github.com/wusung/oh-my-moda/pull/1164
**分支：** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**Head：** 8039f0f339aa22674cdafe3755e722b2d2df9bea
**標題：** ommd 自己執行的 git 不執行 repo 設定的程式
**開立：** task_pr.py 2027-01-01 10:49:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-382
**分支:** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-382-swe-20262869.md（派工），/home/ubuntu/Workspace/oh-my-moda/handoff/D-382-verify-fail.md（退回原因）

本次修正：PR #1164 退回兩項，均已修正並 commit：

1. CI lint job=lint（run 53051497201）callsite_lint FAIL：`agent/repo_git.rs` 有 4 處 `sensitive_command("git")`，`scripts/callsites.json` 僅登記 3。
   - 修正：`scripts/callsites.json` `agent/repo_git.rs` 由 3 改 4，並補理由「第 4 處為 D-385 runs_programs，僅讀 repo 設定偵測可執行鍵，不執行使用者命令（D-385）」。
   - 驗證：`python3 -I scripts/py/callsite_lint.py` → CALLSITE-LINT OK 59。

2. PR #1164 與 main 衝突（GitHub 無法合併）。
   - 修正：在 worktree 內 `git merge main`（不 rebase），解決 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的 mod 字母序衝突（保留 d382_fsmonitor、d385_hooks，補 main 端的 d420_session_start_long，依字母序插入）。
   - 結果：head 與 main 可合併（merge-base --is-ancestor main 通過），`git log --oneline main..HEAD` 如下：

```
8039f0f339 Merge branch 'main' into D-382-swe-20262775
d69a0f0b8d D-382: 修正 CI callsite_lint 退回（repo_git.rs 第 4 處 git 呼叫已登記 scripts/callsites.json，callsite-lint OK），補 2027-01-01 swe-20262869 筆記
ff20e5d73e Merge branch 'main' into D-382-swe-20262775
4c768afd3e D-382: 修正 CI lint callsite 數量不符（repo_git.rs 新增 runs_programs 啟動呼叫未登記 callsites.json），補 sign 筆記
f68dd8f74b D-382: 與 main 合併並解決 PR #1164 衝突（tests/it/main.rs 同時註冊 d378_plans_dir_scope、d382_fsmonitor、d385_hooks），補 2027-01-01 swe-20262817 派工筆記
9013652891 D-382: 修正兩個測試的前置（審查分支、重新導向的寫入核准）
a8a2663b19 Merge branch 'main' into D-382-swe-20262775
d8404d6b0d D-385: 補繼承的 git 設定與 git status 對照測試
f1daa4ecb8 D-385: ommd 內部執行的 git 不執行 repo 的 hook
b240eeea87 D-382: ommd 內部執行的 git 一律停用 core.fsmonitor
```

驗收條件（D-382-merge-platform.md）：
- callsite-lint PASS（已本機驗證：OK 59）
- module_lint PASS（--base 通過）
- bash -n 486 檔失敗 0、shellcheck error 0
- doc-refs PASS
- d385_hooks QUICK PASS（4 項）、d382_fsmonitor QUICK PASS（5 項）
- 本次補執行：`quick_test.py test oh-my-moda-agent --lib repo_git` → QUICK PASS run 53077965055（13 passed, 0 failed）

與 main 已 `git merge main` 解衝突，head 與 main 可合併。同一張 PR #1164 更新、重新 review。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
