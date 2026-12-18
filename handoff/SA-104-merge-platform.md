**Task ID:** SA-104
**PR:** #359 https://github.com/wusung/oh-my-moda/pull/359
**分支：** SA-104-swe-20261779
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261779
**Head：** c0dad5d59f8663db3cb3bf7eabb31f503315a762
**標題：** SA-104 背景會話管理子命令（重派，PR #340 作廢後從最新 main 重開）
**開立：** task_pr.py 2026-12-19 06:53:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-104
分支：SA-104-swe-20261779
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-104-swe-20261779
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-104-swe-20261779.md
需求：REQ-104-background-session-commands.md，驗收條件 AC-104-01～AC-104-06（背景會話管理子命令 agents/attach/logs/stop/kill/rm/respawn）

背景：SA-104 的 task PR #340（分支 SA-104-swe-20261622）CI 持續 FAIL 8-10 次連續，非 ommd 實作缺陷；分支與 main 反覆衝突/過舊，且部分 CI FAIL 可能來自 FIX-instance-test-race 修正合入前的 instance 測試競態。lead 於 2026-12-19 裁決 PR #340 作廢並關閉（pr_close.py PR-CLOSE OK #340），從最新 main 重開分支重派（見 handoff/SA-104-round-limit-lead.md 第 10 次段裁決）。

本次修正（head c0dad5d59）：從最新 main 重開；移除頂層包裝未用 store、補 store 單元測試與真實 binary 成功路徑測試（避開被 .gitignore logs/ 吃掉的 commands/logs/tests.rs，即 PR #340 CI 測試編譯失敗根因）。

改動檔：主為 crates/oh-my-moda-cli/src/commands/background/{mod.rs,tests.rs}，crates/oh-my-moda-cli/tests/sa104_background_flow.rs，plus crates/oh-my-moda-cli/src/{setup.rs,interactive.rs,commands/{agents,attach,kill,logs,respawn,rm,stop}.rs} 與 scripts/module-baseline.json；其餘為 handoff/文件歸檔（SA-104-merge-platform.md、SA-201-merge-platform.md、SA-255-merge-platform.md、PR-358/359-review.md 等歸檔；docs/bootstrap/ommd-watch.md、docs/notes/swe/SA-104.md、docs/notes/swe/SA-255.md、docs/qa/SA-255.md、docs/test-reports/SA-255.md、handoff/SA-255-merge-platform.md 等同步整理）。

驗收條件：AC-104-01～AC-104-06 依 handoff/SA-104-swe-20261779.md 逐條對照。

git log --oneline main..HEAD：
c0dad5d59 SA-104: 從最新 main 重開；移除頂層包裝未用 store、補 store 單元測試與真實 binary 成功路徑測試（避開被 .gitignore logs/ 吃掉的 commands/logs/tests.rs，即 PR #340 CI 測試編譯失敗根因）

**已合入：** PR #359 b5b199796cf2363ebe1516372816b4f47f560733（pr_merge.py）
