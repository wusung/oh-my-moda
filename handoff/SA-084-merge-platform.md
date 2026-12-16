**Task ID:** SA-084
**PR:** #211 https://github.com/wusung/oh-my-moda/pull/211
**分支：** SA-084-swe-20261495
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261495
**Head：** e01e76024ad83f6454e0ff7bc243e4916510f66f
**標題：** SA-084 Auth command
**開立：** task_pr.py 2026-12-16 18:01:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-084
Branch: SA-084-swe-20261495
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261495/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-084-swe-20261495.md

Commits (main..HEAD):
e01e7602 SA-084: 實作 auth 子命令族（REQ-064，--email/--sso/--console/--json/--text）

Changed files and reason:
- crates/oh-my-moda-cli/src/commands/auth/mod.rs：AuthCommands 重寫為 REQ-064 旗標（login --email/--sso/--console；logout 無參數；status --json/--text）。
- crates/oh-my-moda-cli/src/commands/auth/login：從 stdin 讀取 API 金鑰並寫入 0600 憑證檔；空輸入不寫入並 exit 1。
- crates/oh-my-moda-cli/src/commands/auth/logout：冪等清除所有憑證，已登出回報「已是登出狀態」並 exit 0。
- crates/oh-my-moda-cli/src/commands/auth/status：logged_in 以憑證清單本身為準，避免與 active_provider 比對不等導致 loggedIn 為 false。
- docs/notes/swe/SA-084.md：新增 swe 筆記（結果、根因、教訓）。

驗收條件（REQ-064 AC-064-01 ~ AC-064-05）：
- AC-064-01：auth status 未登入輸出 loggedIn:false，exit 0。
- AC-064-02：登入後 status --json loggedIn:true 並帶 account；--text 純文字；登出後 loggedIn:false。
- AC-064-03：auth logout 未登入時不報錯，exit 0（冪等）。
- AC-064-04：憑證檔權限 0600（stat -c %a）。
- AC-064-05：auth login 空輸入/取消時輸出明確錯誤並 exit 1，不寫入憑證值。
驗證方式：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 通過；本機 target/debug/ommd 逐項驗證通過。

**已合入：** PR #211 46e5232bdcdac5fbb443761de5a14a94a0c7a161（pr_merge.py）
