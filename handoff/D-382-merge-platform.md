**Task ID:** D-382
**PR:** #1164 https://github.com/wusung/oh-my-moda/pull/1164
**分支：** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**Head：** 985a7b5fa71dada8843b0970c17a7bc9aa3fcbad
**標題：** D-382: ommd 內部 git 覆寫改以 GIT_CONFIG_* 傳入，保持 argv 子命令在先
**開立：** task_pr.py 2027-01-01 20:10:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-382（PR 檢查沒過，修正）
**分支:** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-382-swe-20262978.md、/home/ubuntu/Workspace/oh-my-moda/handoff/D-382-verify-fail.md（退回原因）、/home/ubuntu/Workspace/oh-my-moda/handoff/D-382-merge-platform.md（驗收條件）

## 本次修正與原因

D-382 的 task PR #1164 CI NEWFAIL 7（run 53078256101）：d114_dialog::ac02_nothing_runs_while_the_dialog_is_open、d114_git_config::enter_worktree_resolves_base_ref_without_running_hooks、d114_print::ac11_git_does_not_run_repo_programs、d235_worktree_paths::listing_failure_does_not_loosen_isolation、d249_exit_worktree::l5_failed_branch_deletion_is_reported 等；並與 main 衝突，GitHub 無法合併。

原因：D-382/D-385 將受信任資料夾內部 git 的 `-c core.fsmonitor=false`、`-c core.hooksPath=/dev/null` 與設定式 hook 停用插在子命令之前，argv 變成 `git -c … <子命令>`：d114 受信任對照組的 fsmonitor/hook 標記不再出現；d235/d249 的假 git 腳本以 `$1 $2` 比對 `worktree list/remove`，第一個參數變成 `-c`，隔離與分支刪除邏輯失效。分支開出後 main 前進，未 merge main 導致 GitHub 無法合併。

修法：`agent/repo_git.rs` `command_at` 受信任分支以 `GIT_CONFIG_KEY_*` / `GIT_CONFIG_COUNT` 傳入覆寫與設定式 hook 停用，保持 `git <子命令>` argv 不變；`disable_config_hooks` 併入 `append_tool_config`；d114 受信任對照組預期改為「不跑 fsmonitor/hook（受信任亦同）」。`scripts/callsites.json` 已在該 commit 內同步登記第 4 處 `sensitive_command("git")`（callsite-lint OK）。`docs/notes/swe/D-382.md` 補本次修正筆記（swe-20262978 節）。

## 改了哪些檔與原因

- `crates/oh-my-moda-agent/src/repo_git.rs`：內部 git 覆寫改以 GIT_CONFIG_* 環境變數傳入，保持 argv 子命令在先，解決 d114/d235/d249 失效（85c9f39203）。
- `scripts/callsites.json`：登記 repo_git.rs 第 4 處 git spawn 入口（callsite_lint 數量對齊）（d69a0f0b8d）。
- `crates/oh-my-moda-cli/tests/it/main.rs`：同步註冊 d382_fsmonitor、d385_hooks（2f07b91011 與 main 合併解衝突，加 main 的 d408_subagent_send）。
- `docs/notes/swe/D-382.md`：補 swe-20262978 與本輪合併筆記（2a90828209、985a7b5fa7）。

## git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775 log --oneline main..HEAD

985a7b5fa7 D-382: 與 main 合併並解決 PR #1164 衝突（tests/it/main.rs 同時註冊 d382_fsmonitor、d385_hooks 與 main 的 d408_subagent_send），補 2027-01-01 swe-20262978 筆記
2a90828209 D-382: 補 swe-20262978 交接筆記（repo_git 覆寫以 GIT_CONFIG_* 傳入，HEAD 已與 main 合併）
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

## 驗收條件（D-382-merge-platform.md）

- callsite-lint PASS（已本機驗證 repo_git 第 4 處已登記 scripts/callsites.json）
- module_lint PASS
- bash -n 486 檔失敗 0
- shellcheck error 0
- doc-refs PASS
- d385_hooks QUICK PASS（4 項）
- d382_fsmonitor QUICK PASS（5 項）
- oh-my-moda-agent --lib repo_git QUICK PASS（13 passed, 0 failed）：https://github.com/wusung/oh-my-moda/actions/runs/53135467612（舊 HEAD 2a90828209，未含本輪 merge；新 HEAD 985a7b5fa7 已觸發重跑，以 GitHub CI 最終結果為準）

本次只修本任務的問題；屬其他任務／阻塞於其他 REQ 的條件不實作，已在 PR 說明逐條說明未做的原因（本次無此類條件）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
