**Task ID:** SA-096
**PR:** #275 https://github.com/wusung/oh-my-moda/pull/275
**分支：** SA-096-swe-20261604
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
**Head：** 1d1394a54b9619eefb16a0602872c8e4e1539f13
**標題：** 修正 CI build FAIL 並重新與 main 可合併（REQ-076 statusline）
**開立：** task_pr.py 2026-12-17 20:01:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-096 修正 PR #275 CI build FAIL 並重新與 main 可合併

Task ID：SA-096
分支：SA-096-swe-20261604
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604

本次修正與原因：
- PR #275 與 main 衝突（head ba3936d5）：已 `git merge main` 解決，保留雙方功能（SA-096 statusline/REQ-076 與 main 的 Context/REQ-080、Vim/REQ-077 並存），未刪除任何子命令。
- CI build 失敗（run 50040874189，cargo build）：`crates/oh-my-moda-cli/src/app.rs` 的 `match args.command.take()` 因先前衝突解決留下孤立的 `Update` 分支（大括號於 :734 提早閉合，:735 的 `Update` 分支誤落 match 之外），已將 `Update` 分支歸回 match 內，使 cargo build 通過。
- 筆記：`docs/notes/swe/SA-096.md` 補 `## 2026-12-17 swe-20261617`（結果／根因／教訓），與修正同一個 commit。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 log --oneline main..HEAD`：
1d1394a5 Merge branch 'main' into SA-096-swe-20261604
aef493cc SA-096: 修正 app.rs match 結構錯誤，使 cargo build 可通過（Update 指令分支歸回 match 內）
ba3936d5 SA-096: 併入 main 並解決 app.rs/args.rs 衝突（statusline 與 Vim 並存；settings.rs 回到 module 基準線 1529 行）
16d9fdea SA-096: 修 CI lint FAIL（settings.rs 回到 module 基準線 1529 行）
07bbaff3 Merge branch 'main' into SA-096-swe-20261604
12eb8443 SA-096: 合併 main 並解決 PR #275 與 main 的衝突（statusline 與 checkpoint 並存）
b3fdb5bc SA-096: 實作 Status line（REQ-076）

驗收條件（PR 紀錄 SA-096-merge-platform.md）：
- cargo check --workspace--tests：EXIT=0
- cargo test --workspace--no-fail-fast：TEST_EXIT=0（822 passed / 0 failed）
- module_lint：LINT_EXIT=0，未引入新違規（MODULE-LINT OK 226）
- PR 與 main 可合併（worktree 已 `git merge main`，已解決衝突）
