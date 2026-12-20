**Task ID:** MAIN-CI-fail-cd682be20296
**PR:** #460 https://github.com/wusung/oh-my-moda/pull/460
**分支：** MAIN-CI-fail-cd682be20296-swe-20261923
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-cd682be20296-swe-20261923
**Head：** aa4174873369138d319714a6f86c182827372acd
**標題：** MAIN-CI-fail-cd682be20296: deny.toml 允許 MIT-0、補 oh-my-moda-mcp clarify
**開立：** task_pr.py 2026-12-20 08:57:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**純文件：** 是（只改 deny.toml 的 CI 授權設定，無 crates 改動）

**Task ID:** MAIN-CI-fail-cd682be20296
**分支：** MAIN-CI-fail-cd682be20296-swe-20261923
**worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-cd682be20296-swe-20261923

## 本次修正與原因
main CI `deps` job（cd682be20296）`cargo deny check licenses` 失敗，依 lead 裁決修 `oh-my-moda/deny.toml`：
1. `[licenses] allow` 加 `"MIT-0"`（來源 borrow-or-share，jsonschema 相依；OSI 核准、與 MIT 散布相容）。
2. 新增 `[[licenses.clarify]] crate = "oh-my-moda-mcp" expression = "MIT"`，放在 oh-my-moda-hooks 與 oh-my-moda-model 之間。
3. 核對：`cargo metadata --no-deps` 列出 8 個工作區 crate（agent、cli、config、hooks、mcp、model、skills、ui）皆無 license 欄位，補完後全部有 clarify。另以 `cargo metadata` 全依賴授權比對 allow 清單，MIT-0 是唯一缺漏（aws-lc-sys 的 MIT-0 位於 OR 選項）。

## 驗證
- 本機 `cargo install cargo-deny` 被 CARGO-GATE 擋下，未能本機跑 `cargo deny check`；以 CI `deps` job 為最終判定。
- `cargo check --workspace --tests`：Finished。
- `cargo test --workspace --no-fail-fast`：96 suites，1433 passed、2 failed——`commands::plugin::install::tests::{install_command_exit_zero_no_stderr_both_false, run_install_commands_aggregates_any_failure}`（`assertion failed: !printed`），單獨跑 `cargo test -p oh-my-moda-cli --bin ommd plugin::install` 為 `9 passed; 0 failed`，屬全量並行負載下的既有 flaky，與本次只改 deny.toml 無關，未在本單處理。

## 未做（範圍外）
- jsonschema resolve-http 不經 TLS 政策：由 D-045 處理。

## Commits
```
aa4174873 MAIN-CI-fail-cd682be20296: deny.toml 白名單加 MIT-0（borrow-or-share）、補 oh-my-moda-mcp clarify
```

## 驗收條件
- CI `deps` job（`cargo deny check advisories licenses bans`）中 licenses、bans 通過。
- 其餘 CI job 與 main 相同。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #460 79276fb91d328a652281b848d44a754ecdaea1de（pr_merge.py）
