**Task ID:** SA-084
**PR:** #503 https://github.com/wusung/oh-my-moda/pull/503
**分支：** SA-084-swe-20261986
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261986
**Head：** bc4549b49df57110506a53ec7568bc2fa8f4c9f9
**標題：** Redo 核實退回判定過期，驗收腳本 5/5 PASS（僅補筆記）
**開立：** task_pr.py 2026-12-20 14:15:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純文件：** 是
**Task ID:** SA-084（Redo；merge-guard 退回修正）
**分支:** SA-084-swe-20261986
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-084-swe-20261986
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-084-swe-20261989.md

## Commits（git log --oneline main..HEAD）
```
bc4549b49 SA-084: merge-guard 退回（純文件 PR 缺標記），補筆記；PR 說明加「純文件：是」
34d8acdc7 SA-084: Redo 核實退回判定過期（修正 6f867df81 已含於 v0.8.0-rc.5+，驗收腳本 5/5 PASS），補筆記
```

## 本次修正
- merge-guard 退回原因：「crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」」。
- 本 PR 只改 docs/notes/swe/SA-084.md，屬純文件：說明首行加 `**純文件：** 是`，補本輪筆記。不改程式碼。

## 結論（沿用上一輪）
退回判定過期，**本 PR 不改程式碼**。請 qa 依現行部署重驗。
- 最後一次 qa 實測：2026-12-18 09:54 @ b377d3599。
- 修正 6f867df81（auth status 以憑證庫任一憑證判 loggedIn）於 2026-12-18 10:58 合入，晚於該次實測，`git merge-base --is-ancestor 6f867df81 b377d3599` 的結果是「不是祖先」；v0.8.0-rc.5 起的 tag 都已包含此修正。
- tests/acceptance/SA-084.sh 用 worktree build 與已部署的 ommd 0.8.0-rc.10 各跑一次，兩者都是 5/5 PASS（#2 login→status→logout 鏈、#4 `~/.moda/auth.json` 0600）。

## 驗證
- `cargo check --workspace --tests`：Finished（exit 0）
- `cargo test --workspace --no-fail-fast`：118 個 test result 行，passed=1591、failed=1。唯一失敗：`d018_input_echo::d018_per_key_echo_visible_before_enter`（PTY 時序，並行負載下逾時 10.02s），單獨重跑 3 次都是 4/4 PASS。本 PR 沒有程式碼改動，判定與本任務無關。
- 最後一行：`test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## 驗收條件
AC-064-01～05（REQ-064-auth-command.md）：現行驗收腳本全數 PASS。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #503 6294e46f12c1a78b505a766e5a1a91f9e5217113（pr_merge.py）
