**Task ID:** MAIN-CI-fail-37b292303660
**PR:** #762 https://github.com/wusung/oh-my-moda/pull/762
**分支：** MAIN-CI-fail-37b292303660-swe-20262377
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-37b292303660-swe-20262377
**Head：** cee2d3d8794db9b6dc793b22a24f4cf45ef2fffa
**標題：** MAIN-CI-fail-37b292303660: 「連線被拒」測試改用固定的埠 1，修正偶發失敗
**開立：** task_pr.py 2026-12-24 11:32:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** MAIN-CI-fail-37b292303660（backlog D-253）
**分支：** MAIN-CI-fail-37b292303660-swe-20262377
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-37b292303660-swe-20262377

## 修正與原因
main CI run 51464602194 的 `sa341_http_hook failures_continue_by_default_and_block_on_request` 偶發失敗。測試先綁定 `127.0.0.1:0` 再釋放，假設該埠之後一定拒絕連線；並行案例的 stub 也綁 `:0`，可能拿到同一個埠。此根因由 CI 紀錄與讀碼推得，本機沒有重現。

改用固定的 `127.0.0.1:1`（`:0` 不會配到它），共 6 處。只改測試碼；沒有放寬斷言、加重試或改成循序執行。`d151_support::closed_port` 唯一的呼叫端是 `d151_mcp_env_secrets.rs` 的 `refused`，用途是期待被拒，所以一併改。

## Commit
```
cee2d3d87 MAIN-CI-fail-37b292303660: 「連線被拒」測試改用固定的埠 1，避免並行 stub 取得已釋放的埠
```

## 驗收
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：282 個測試執行檔，3983 passed、0 failed、10 ignored；含第 2 點改到的所有測試。
- `cargo test -p oh-my-moda-cli --test sa341_http_hook`：循序連續 20 次，每次 12 passed、0 failed。
- `module_lint.py`：MODULE-LINT OK。
- 待 CI 確認：build-test 為 success，且 `cargo test` 步驟不是 skipped。

## 未做（不在退回檔的清單內）
另有 4 處同樣是「綁定、釋放、期待被拒」，本 PR 沒有改，仍可能偶發：
- `oh-my-moda-hooks/src/http/tests.rs:136`
- `oh-my-moda-cli/tests/remote_control_client.rs:118`
- `oh-my-moda-cli/tests/d123_update.rs:183`
- `oh-my-moda-cli/tests/d216_mode_row_api_error.rs:261`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #762 7cb56a617189276136cc98d8377414c95960206a（pr_merge.py）
