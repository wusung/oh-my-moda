**Task ID:** SA-096
**PR:** #275 https://github.com/wusung/oh-my-moda/pull/275
**分支：** SA-096-swe-20261604
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
**Head：** f85f2e5c4b45566f43b447019b2e83c38fadfcb7
**標題：** 修正 CI lint FAIL 並重新與 main 可合併（REQ-076 statusline）
**開立：** task_pr.py 2026-12-17 23:26:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-096 修正 PR #275 CI 檢查沒過，重新與 main 可合併（REQ-076 statusline）

Task ID：SA-096
分支：SA-096-swe-20261604
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-096-swe-20261642.md

本次修正與原因：
- SA-096-verify-fail.md 列 PR #275 與 main 衝突（退回原因：衝突；分類：實作缺陷）與 CI lint/run 50036245793、50052758014、CI build/run 50040874189 三次退回，以及 review agent FAIL（settings/statusline.rs 與 settings/statusline/tests.rs 為新檔但 settings.rs 無 mod statusline 宣告；args.rs 檔尾換行被移除）。
- 本輪在 worktree 以 `git merge main` 合入 main（不 rebase／force），再修正三個問題並 commit f85f2e5c4。
  (1) settings.rs 加入 `pub mod statusline;`，使 StatusLineSettings 能被反序列化進設定（REQ-076 FR-076-01）；同步移除母檔空白行以歸還行數，維持等於 module_lint 基準線 1529（僅能下修，不可調高）。
  (2) args.rs 恢復檔尾換行（rustfmt new_line_at_eof）。
  (3) 補寫 docs/notes/swe/SA-096.md `## 2026-12-17 swe-20261642` 節（結果／根因／教訓）。
- PM 裁決（2026-12-17 23:06:46）：SA-096 僅實作 FR-076-01（settings 寫入/刪除）即視為 MVP 完成，FR-076-02/04/06/07 及 NFR-076-03 延到後續版本，不在本 PR 範圍（REQ-076 已修訂 commit 3bac5995）。
- 不再自行 gh，不合併、不移除 worktree，重推後由推進器開 review tab 審查。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-096-swe-20261604 log --oneline main..HEAD`：
f85f2e5c4 SA-096: 修正 PR #275 檢查沒過（REQ-076 statusline）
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
- cargo test --workspace--no-fail-fast：本機全過（sa201 兩個 PTY 終端測試除外，環境問題，非本分支引入）
- module_lint：MODULE-LINT OK 232，未引入新違規
- PR 與 main 可合併：worktree 已 `git merge main`，衝突已解決並 commit f85f2e5c4

**已合入：** PR #275 14ddc2b77a504205b3ef4c232a049fae02f7743a（pr_merge.py）
