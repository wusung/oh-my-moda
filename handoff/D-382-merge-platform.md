**Task ID:** D-382
**PR:** #1164 https://github.com/wusung/oh-my-moda/pull/1164
**分支：** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**Head：** 2f07b91011078dddc9a7bf5d63ba0dc5c2c9f5d2
**標題：** ommd 自己執行的 git 不執行 repo 設定的程式
**開立：** task_pr.py 2027-01-01 18:04:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-382
**分支:** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-382-swe-20262945.md（本輪修正），/home/ubuntu/Workspace/oh-my-moda/handoff/D-382-verify-fail.md（退回原因）

本次修正：與 main 合併並解決 PR #1164 與 main 的衝突；HEAD 85c9f39203 的 GIT_CONFIG_* 修法保留，CI NEWFAIL 7 已重驗通過。

原因：D-382/D-385 將受信任資料夾內部 git 的 `-c core.fsmonitor=false`、`-c core.hooksPath=/dev/null` 與設定式 hook 停用插在子命令之前，argv 變成 `git -c … <子命令>`：d114 受信任對照組的 fsmonitor/hook 標記不再出現（ac02 失敗）；d235/d249 的假 git 腳本以 `$1 $2` 比對 `worktree list/remove`，第一個參數變成 `-c`，隔離與分支刪除邏輯失效（d235 listing_failure、d249 l5 失敗）。

修法：`repo_git.rs::command_at` 受信任分支以 `GIT_CONFIG_KEY_*` / `GIT_CONFIG_COUNT` 傳入覆寫與設定式 hook 停用，保持 `git <子命令>` argv 不變；`disable_config_hooks` 併入 `append_tool_config`。d114 受信任對照組預期為「不跑 fsmonitor/hook（受信任亦同）」。`docs/notes/swe/D-382.md` 補本次修正筆記。

驗證（本機 + GitHub quick_test）：
- `check oh-my-moda-agent`：QUICK PASS local 2f07b9101
- `oh-my-moda-agent --lib repo_git`：13 passed, 0 failed（run 53120937192）
- `d114_dialog`：18 passed（run 53121178154，含 ac02）
- `d114_git_config`：9 passed（run 53121489492，含 enter_worktree_resolves_base_ref_without_running_hooks）
- `d114_print`：10 passed（run 53121722806，含 ac11）
- `d235_worktree_paths`：7 passed（run 53121952326，含 listing_failure_does_not_loosen_isolation）
- `d249_exit_worktree`：24 passed（run 53122249540，含 l5_failed_branch_deletion_is_reported）
- `d382_fsmonitor`：5 passed（run 53122535245）
- `d385_hooks`：4 passed（run 53122857445）

`git log --oneline main..HEAD`：

```
2f07b91011 D-382: 與 main 合併並解決 PR #1164 衝突（tests/it/main.rs 同步註冊 d382_fsmonitor、d385_hooks），補 2027-01-01 swe-20262945 筆記
85c9f39203 D-382: 內部 git 覆寫改以 GIT_CONFIG_* 傳入，保持 argv 子命令在先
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

驗收條件（D-382-merge-platform.md）：callsite-lint PASS、module_lint PASS、bash -n 486 檔失敗 0、shellcheck error 0、doc-refs PASS、d385_hooks QUICK PASS（4 項）、d382_fsmonitor QUICK PASS（5 項）、oh-my-moda-agent --lib repo_git QUICK PASS（13 passed, 0 failed）。本次本機與 GitHub 已驗證 repo_git 與 d114/d235/d249/d382/d385；其餘（callsite-lint、module_lint、shell、doc-refs、CI 全套）由 CI 執行。

同一張 PR #1164 更新、重新 review。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
