**Task ID:** SA-210
**PR:** #590 https://github.com/wusung/oh-my-moda/pull/590
**分支：** SA-210-swe-20262165
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165
**Head：** 7e592d8a540785ecc695b6be11f96a15d61d54b6
**標題：** SA-210: 修正 PR #590 CI lint 失敗（interactive_loop 縮至 baseline 以下；提示符改為 >）
**開立：** task_pr.py 2026-12-22 11:53:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
Branch: SA-210-swe-20262165
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165/oh-my-moda
Original handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20262185.md

## 本次修正

修正 PR #590 CI lint 失敗（run 50958740894，job=lint；見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-verify-fail.md 末段「重驗：PR #590 CI FAIL」）：

1. crates/oh-my-moda-cli/src/interactive.rs：把 interactive_loop 內的固定底部 bar 狀態列計算與下分隔線／狀態列印出拆為 bottom_status_line、print_bottom_status 兩輔助函式，單一函式行數 239→229，低於 AGENTS.md 模組化 baseline 235（module_lint 由 FAIL 變 MODULE-LINT OK，SHRINK 235→229）。
2. crates/oh-my-moda-cli/src/render.rs：input_prompt() 改為只輸出 ASCII ">"（移除 bullet_glyph() == "●" 時輸出 "❯ " 的分支），符合 2026-12-16 PM 對 REQ-207 FR-207-03/09、AC-207-03/AC-207-09 的釐清（提示符 ">"，不客製化）；REQ-207 文件本身不修訂。
3. crates/oh-my-moda-cli/src/interactive/goal_command.rs：repl_bottom_prompt docstring 的提示符寫法由 "❯ " 改為 ">"。
4. docs/notes/swe/SA-210.md：追加 2026-12-22 swe-20262185 筆記（結果／根因／教訓）。

本次修正只針對本任務 lint 退回項目與同任務已知的 REQ-207 提示符衝突；未動 REQ-207 文件，也未動與渲染無關的檔。

git log --oneline main..HEAD：
7e592d8a5 SA-210: 修正 PR #590 CI lint 失敗（interactive_loop 拆底部 bar 輔助函式，239 行→229 行＜baseline 235；render.rs input_prompt 改為固定 ">"，符合 2026-12-16 REQ-207 FR-207-03/09/10 釐清，REQ-207 文件不改）
541bb3e6c SA-210: 實作固定底部輸入區（render/interactive/goal_command），嚴格 AC-207-14 pty 驗收，sa210_pty.py 進 repo

## 驗收條件
- cargo check --workspace --tests：worktree 通過
- cargo test --workspace --no-fail-fast：auth::tests::resolve_auth_source_*、sa096_statusline 等認證／憑證環境失敗與本 diff 無關（base commit 相同），其餘全綠
- module_lint：MODULE-LINT OK（無新違規；interactive_loop 239→229 ＜ baseline 235）
- shellcheck tests/acceptance/SA-210.sh：僅 SC2034 警告，無 error
- clippy：本地 cargo 閘門擋本機編譯，以 GitHub Actions CI 為最終判定
