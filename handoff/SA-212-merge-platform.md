**Task ID:** SA-212
**PR:** #417 https://github.com/wusung/oh-my-moda/pull/417
**分支：** SA-212-swe-20261879
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-212-swe-20261879
**Head：** 6722982ec38d313790952735b60248ba7191141e
**標題：** SA-212: --remote-control-client option
**開立：** task_pr.py 2026-12-20 02:42:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-212: `--remote-control-client <ADDR>`（REQ-208）

**變更**
- 新增 `crates/oh-my-moda-cli/src/remote_client_addr.rs`（lib.rs 依字母序登記）：`host[:port]` 解析，預設 port 15001，支援 `[::1]`／`[::1]:port`／裸 IPv6；空 host、非法 port 拒絕（FR-208-01）。單元測試在 `remote_client_addr/tests.rs`。
- `remote_control.rs` `RemoteControlClient::connect(initial, one_shot)`：連線逾時 10s（NFR-208-01）；連線失敗 `Failed to connect to <addr>`、驗證失敗 `authentication failed: server rejected the key (...)`，未設 `$OMMD_REMOTE_KEY` 時附提示，交握中被關閉另有訊息（FR-208-03／05）；positional prompt 經協議送出，`--print` 送一次後轉印輸出至伺服器關閉（FR-208-04）。
- `app.rs`：改用 `normalize_remote_addr`（ADDR 非法 exit 2），轉送 prompt 與 `--print`。async_main 行數未超基準。
- 新增 `tests/remote_control_client.rs`：以假伺服器驗 AC-208-01～04、錯誤 key、非法 ADDR。

**驗證**
- `cargo check --workspace --tests`：EXIT 0
- `cargo test --workspace --no-fail-fast`：EXIT 0，1262 passed／0 failed
- `scripts/py/module_lint.py`：MODULE-LINT OK

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #417 c10de1db156b0dd598cf18167accda60afb91d68（pr_merge.py）

**已合入：** PR #417 c10de1db156b0dd598cf18167accda60afb91d68（pr_merge.py）
