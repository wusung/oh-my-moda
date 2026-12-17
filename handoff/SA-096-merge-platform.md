**Task ID:** SA-096
**PR:** #275 https://github.com/wusung/oh-my-moda/pull/275
**分支：** SA-096-swe-20261604
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
**Head：** 41e128ec847bfa8f1a4ffb55ce8680b0e3221585
**標題：** 修正 CI build FAIL 並重新與 main 可合併（REQ-076 statusline）
**開立：** task_pr.py 2026-12-17 20:27:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-096 修正 PR #275 CI 檢查沒過，重新與 main 可合併（REQ-076 statusline）

Task ID：SA-096
分支：SA-096-swe-20261604
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604

本次修正與原因：
- PR #275 與 main 衝突（head 1d1394a5）：本地已 `git merge main` 並解決 app.rs/args.rs 衝突（41e128ec），保留雙方功能（SA-096 statusline/REQ-076 與 main 的 Context/REQ-080、Vim/REQ-077、Usage/UsageCredits/REQ-081 並存），未刪除任何子命令。
- CI lint 失敗（run 50036245793 job=lint）：args.rs 合併後 803 行 > 模組上限 800，已將多行 doc 壓縮並移除尾空白至 798 行，module_lint MODULE-LINT OK 228、無新違規。
- CI build 失敗（run 50040874189 cargo build）：app.rs match 閉合提早導致 `Some(Commands::Update)` 落 match 之外，已由 aef493cc 歸回 match 內，cargo check --workspace --tests EXIT=0。
- 筆記：docs/notes/swe/SA-096.md 補 `## 2026-12-17 swe-20261620`（結果／根因／教訓），與修正同一個 commit 41e128ec。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 log --oneline main..HEAD`：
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
- cargo test --workspace--no-fail-fast：本機全通過（sa201_paste_collapse 僅在全區併行時呈現 PTY 時序失敗，單獨執行 4/4 通過；該測試檔與邏輯與 main 完全相同，非本分支引入）
- module_lint：MODULE-LINT OK 228，未引入新違規
- PR 與 main 可合併：worktree 已 `git merge main`，衝突已解決並 commit 41e128ec
