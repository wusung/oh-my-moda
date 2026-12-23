**Task ID:** MAIN-CI-fail-9ea27610b461
**PR:** #672 https://github.com/wusung/oh-my-moda/pull/672
**分支：** MAIN-CI-fail-9ea27610b461-swe-20262289
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-9ea27610b461-swe-20262289
**Head：** 8590022515bd5cbc47200bdbaa86c3f07e26c3c2
**標題：** MAIN-CI-fail-9ea27610b461: d052 測試改比對新的工具不存在訊息
**開立：** task_pr.py 2026-12-23 08:09:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正 main 的 CI 失敗（run 51201849568，9ea27610b）：`d052_mcp_session_load.rs` 有 5 項測試仍比對舊的「工具不存在」訊息，擋住所有 PR 的 CI。

- Task ID：MAIN-CI-fail-9ea27610b461
- 分支：`MAIN-CI-fail-9ea27610b461-swe-20262289`
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-9ea27610b461-swe-20262289`
- 交接單：`handoff/MAIN-CI-fail-9ea27610b461-swe-20262289.md`
- Commit：`859002251` MAIN-CI-fail-9ea27610b461: d052 測試改比對新的工具不存在訊息

## 原因

#631（D-065）依 REQ-016 FR-016-07 把訊息改成 `No such tool available: <Name>. …`，這個測試的 `refused()` 仍找 `Tool mcp__<server>__echo not found`。工具呼叫確實有被拒絕，產品行為正確，只有測試過期。

## 改動

只改 `oh-my-moda/crates/oh-my-moda-cli/tests/d052_mcp_session_load.rs` 的比對字串，沒有改產品碼。

`refused()` 也用在 `assert_loaded` 的反向斷言。舊字串不會再出現，該斷言因此永遠成立；改完後才恢復檢查作用。

## 驗收條件

- 本 PR 的 CI build-test 通過，`d052_mcp_session_load` 的 5 項失敗消失。
- `crates/` 內沒有殘留 `__echo not found`（已用 `rg` 確認）。

本機沒有編譯或執行測試，由 CI 判定。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #672 f06d958c09fceafc5fa6d4412930b33cf23505d2（pr_merge.py）
