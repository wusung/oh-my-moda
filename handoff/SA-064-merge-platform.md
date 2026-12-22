**Task ID:** SA-064
**PR:** #551 https://github.com/wusung/oh-my-moda/pull/551
**分支：** SA-064-swe-20262101
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-064-swe-20262101
**Head：** 6a1efcd9bfb43785e9cea7ee513aa2c3282b5936
**標題：** Redo AC-064-05 TTY Ctrl-C 取消攔截 SIGINT 並輸出取消訊息
**開立：** task_pr.py 2026-12-21 07:04:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-064 Redo（AC-064-05 TTY Ctrl-C 取消）：修正 PR lint 失敗

**Task ID:** SA-064
**分支:** SA-064-swe-20262101
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-064-swe-20262101
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-064-swe-20262108.md
**主 tree hash:** git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h = ea869f93a；AGENTS.md = 45 行
**git log --oneline main..HEAD:** c830b4b71 SA-064: Redo AC-064-05 TTY Ctrl-C 取消攔截 SIGINT 並輸出取消訊息
6a1efcd9b SA-064: 修正 PR lint 失敗，拆 auth login run 為輔助函式

## 本次修正與原因

PR #551 CI lint 失敗（run 50688734068，job=lint；見 handoff/SA-064-verify-fail.md）：本機重現
`VIOLATION fn oh-my-moda/crates/oh-my-moda-cli/src/commands/auth/login.rs::run 104 > 100`，
`run()` 未列於 module-baseline.json，擋下合入 main。

swe-20262101 Redo 在 TTY 分支加入 `ReadResult::Interrupted` 處理與取消訊息，使 `run()` 膨脹至 104 行，
超 AGENTS.md 單一函式 100 行上限。本次修正將 `run()` 拆為四個輔助函式（resolve_login_method、
resolve_login_provider、read_tty_key、read_stdin_key），行為不變，各函式皆 ≤100 行；AC-064-05 TTY
Ctrl-C 取消邏輯保留（輸出 "Error: 登入取消（Ctrl-C），未儲存任何憑證"、process::exit(130)、不寫憑證）。

補 docs/notes/swe/SA-064.md `## 2026-12-21 swe-20262108` 筆記（結果／根因／教訓）。

驗收條件對應（僅 Ctrl-C 取消路徑，依 PM 裁決；#1～#5 無回歸，不動作）：
- AC-064-05：TTY Ctrl-C 取消時輸出明確錯誤訊息、以 130 結束、不殘留半完成憑證檔。
- AC-064-01～04、非 TTY 取消：維持原行為，未修改。

## 驗證
- `cargo check --workspace --tests`：Finished（exit 0）。
- `cargo test --workspace --no-fail-fast`：所有目標通過，唯 oh-my-moda-agent --lib 的 3 個 auth-source 測試、
  oh-my-moda-cli auth_status/d018_input_echo 失敗為與本動作無關的預先存在失敗（HEAD 回復即重現，已確認）。
- `python3 -I scripts/py/module_lint.py --repo .`：MODULE-LINT OK 498（exit 0）。

不合併、不移除 worktree、不直接執行 gh；推進器之後會關本 tab。

**已合入：** PR #551 5c0b83b031065c5e8d90f43c996975f0bbeebfba（pr_merge.py）

**已合入：** PR #551 5c0b83b031065c5e8d90f43c996975f0bbeebfba（pr_merge.py）
