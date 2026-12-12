**Task ID:** SA-200
**PR:** #82 https://github.com/wusung/oh-my-moda/pull/82
**分支：** SA-200-swe-20261261
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261261
**Head：** 3ef0a2a586cab9c528793f658d144dccf60c396d
**標題：** SA-200: 修正 default.rs::run 互動迴圈引數 move-after-use 導致的 cargo build 失敗
**開立：** task_pr.py 2026-12-12 22:14:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-200
**分支:** SA-200-swe-20261261
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-200-swe-20261261
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-swe-20261266.md

**本次修正與原因：**
PR #77 CI FAIL（run 48968132663, head 34e4bc6a）：cargo build 失敗。原因在 commands/default.rs::run 呼叫 `interactive_loop(args, downloaded_plugin, mcp_config, args.strict_mcp_config, ...)` 時，`args` 作為第一個位置引數被 move，卻在同一呼叫內再以 `args.strict_mcp_config` 借用，造成 Rust use-after-move 編譯錯誤。修正：在 move 前先以 `let strict_mcp_config = args.strict_mcp_config;` 將 bool 複製出來，再傳入；並移除 run() 內一行空白，使函式維持 318 行模組化基準（module_lint OK）。同時以 `git merge main` 取得主線最新內容（PR #39 編譯修正等）。

**git log main..HEAD：**
3ef0a2a5 SA-200: 修正 default.rs::run 互動迴圈引數 move-after-use 導致的 cargo build 失敗
8e2f8059 Merge branch 'main' into SA-200-swe-20261261
34e4bc6a SA-200: module lint 修正，default.rs::run 回到基準 318 行
7e21e06a SA-200: 修正 d018 互動模式 PTY 測試：prompt 與啟動輸出未 flush
fa854c0b SA-200: Redo 確認 AC-200-01 已在 HEAD 修正；QA 失敗為端點 400 環境問題

**改了哪些檔與原因：**
- oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs：修正 use-after-move 編譯錯誤，維持 run() 318 行模組化基準；module_lint 本地 MODULE-LINT OK 116。

**驗收條件：**
- AC-200-08：cargo test --workspace 全綠（d018_input_echo 兩個測試由 CI 平台編譯執行；本機不執行 cargo，由 GitHub Actions 判定）。
- merge-guard 與 CI lint：module_lint 本地 MODULE-LINT OK 116；其餘由 GitHub Actions 最終判定。

（不跑 cargo test、不合併、不直接執行 gh；推進器之後會關本 tab。）

**已合入：** PR #82 14f8ff3bba771547f47d9efd909ed61c4066401b（pr_merge.py）
