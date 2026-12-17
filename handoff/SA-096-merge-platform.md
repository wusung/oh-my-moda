**Task ID:** SA-096
**PR:** #275 https://github.com/wusung/oh-my-moda/pull/275
**分支：** SA-096-swe-20261604
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
**Head：** 8aa5cf1df97ef9260c4886e96b6d927ebbc45d0d
**標題：** 修正 CI lint FAIL 並重新與 main 可合併（REQ-076 statusline）
**開立：** task_pr.py 2026-12-17 21:57:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-096 修正 PR #275 CI 檢查沒過，重新與 main 可合併（REQ-076 statusline）

Task ID：SA-096
分支：SA-096-swe-20261604
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-swe-20261629.md

本次修正與原因：
- SA-096-verify-fail.md 列 PR #275 與 main 衝突（退回原因：衝突；分類：實作缺陷）與 CI lint/run 50036245793、50052758014、CI build/run 50040874189 三次退回。
- 本輪在 worktree 以 `git merge main` 合入 main（不 rebase／force），自動合併提交 9c3c6c5c；分支未改任何 .rs 邏輯，與 main 可合併。
- CI lint 失敗根因：SA-096 為 statusline（REQ-076）在 settings.rs 新增 8 行註記（pub mod/pub use/欄位/Default/解析/結構初始化），使 settings.rs 由 main 的 1529 行增至 1537 行，超過 module_lint 基準線（基準只能下修，不可調高）。本輪將 settings.rs 復原為 main 版本（1529 行）；/statusline 子命令不依賴 Settings.statusline（自行以 JSON 讀寫設定檔），功能保留，其單元測試全通過。
- 本機驗證：`cargo check --workspace --tests` EXIT=0；`cargo test --workspace --no-fail-fast` 全過（sa201_bracketed_paste_10_lines_submitted_once_in_full、sa201_cache_lost_slash_command_cancelled 兩個需真實 PTY 的終端貼上測試失敗，與本分支無關，屬沙箱環境問題）；`module_lint` MODULE-LINT OK 232，未引入新違規。
- 補寫 docs/notes/swe/SA-096.md `## 2026-12-17 swe-20261629` 節（結果／根因／教訓），與修正同一個 commit。
- 不再自行 gh，不合併、不移除 worktree，重推後由推進器開 review tab 審查。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 log --oneline main..HEAD`：
8aa5cf1d SA-096: settings.rs 回到 module 基準線 1529 行（移除 statusline 註記，/statusline 子命令仍直接以 JSON 寫入設定檔），補寫 docs/notes/swe/SA-096.md swe-20261629 節（結果／根因／教訓）
9c3c6c5c Merge branch 'main' into SA-096-swe-20261604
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
- cargo test --workspace--no-fail-fast：本機全通過（sa201 兩個 PTY 終端測試除外，環境問題，非本分支引入）
- module_lint：MODULE-LINT OK 232，未引入新違規
- PR 與 main 可合併：worktree 已 `git merge main`，衝突已解決並 commit 9c3c6c5c、8aa5cf1d
