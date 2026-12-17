**Task ID:** SA-096
**PR:** #275 https://github.com/wusung/oh-my-moda/pull/275
**分支：** SA-096-swe-20261604
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
**Head：** df3db30c67bedfbb835eff9c729fccbb2f2d27b3
**標題：** 修正 CI build FAIL 並重新與 main 可合併（REQ-076 statusline）
**開立：** task_pr.py 2026-12-17 20:53:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-096 修正 PR #275 CI 檢查沒過，重新與 main 可合併（REQ-076 statusline）

Task ID：SA-096
分支：SA-096-swe-20261604
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604

本次修正與原因：
- SA-096-verify-fail.md 列 PR #275 與 main 衝突（退回原因：衝突；分類：實作缺陷）與 CI lint（run 50036245793、50052758014）、CI build（run 50040874189 cargo build 失敗）三次退回。
- 前輪 41e128ec 已以 `git merge main` 解決 app.rs/args.rs 衝突（statusline 與 Vim、Usage/UsageCredits 並存，未刪任何子命令）、修正 app.rs match 閉合使 `Some(Commands::Update)` 歸回 match 內，args.rs 壓至 798 行使 module_lint 通過；本輪僅補寫 docs/notes/swe/SA-096.md `## 2026-12-17 swe-20261624` 節（結果／根因／教訓），與修正同一個 commit df3db30c。
- 本機驗證：`cargo check --workspace --tests` EXIT=0；`cargo test --workspace --no-fail-fast` 全過（67 個 test result: ok，0 失敗）；module_lint 未變更任何 .rs 檔，與前輪 MODULE-LINT OK 228 相同。
- 不再自行 gh，不合併、不移除 worktree，重推後由推進器開 review tab 審查。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 log --oneline main..HEAD`：
df3db30c SA-096: 本機 cargo check --workspace--tests 與 cargo test --workspace--no-fail-fast 全通過，補寫 swe-20261624 筆記（結果／根因／教訓）
41e128ec SA-096: 合入 main 並解決 app.rs/args.rs 衝突（statusline 與 Vim、Usage/UsageCredits 並存）；args.rs 縮減使 module_lint 通過；補 swe-20261620 筆記
1d1394a5 Merge branch 'main' into SA-096-swe-20261604
aef493cc SA-096: 修正 app.rs match 結構錯誤，使 cargo build 可通過（Update 指令分支歸回 match 內）
ba3936d5 SA-096: 併入 main 並解決 app.rs/args.rs 衝突（statusline 與 Vim 並存；settings.rs 回到 module 基準線 1529 行）
16d9fdea SA-096: 修 CI lint FAIL（settings.rs 回到 module 基準線 1529 行）
07bbaff3 Merge branch 'main' into SA-096-swe-20261604
12eb8443 SA-096: 合併 main 並解決 PR #275 與 main 的衝突（statusline 與 checkpoint 並存）
b3fdb5bc SA-096: 實作 Status line（REQ-076）

驗收條件（PR 紀錄 SA-096-merge-platform.md）：
- cargo check --workspace--tests：EXIT=0（本機已通過）
- cargo test --workspace--no-fail-fast：本機全通過
- module_lint：MODULE-LINT OK 228，未引入新違規
- PR 與 main 可合併：worktree 已 `git merge main`，衝突已解決並 commit df3db30c
