**Task ID:** SA-015
**PR:** #596 https://github.com/wusung/oh-my-moda/pull/596
**分支：** SA-015-swe-20262201
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-015-swe-20262201
**Head：** da1951570a5d7b17892e1649837f83693c87ccf6
**標題：** SA-015: --add-dir 額外存取目錄旗標（對標 Claude Code）
**開立：** task_pr.py 2026-12-22 19:09:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-015
**分支：** SA-015-swe-20262201
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-015-swe-20262201
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-015-swe-20262201.md

```
da1951570 SA-015: --add-dir 旗標：額外存取目錄（對標 Claude Code）
```

## 改動
- `config/src/add_dir.rs`（新）：解析、註冊、顯示；`block::working_directories` 併入。
- `cli/src/args.rs`、`setup.rs`：旗標與啟動註冊（早於 `--worktree` 切換 cwd）。
- `agent/src/claude_md.rs`、`agent.rs`：`--bare` 載入額外目錄的 CLAUDE.md／AGENTS.md。
- `/permissions`（互動與 `-p`）：列出額外工作目錄。

## 驗收條件
| AC | 測試（`cli/tests/d015_add_dir_cli.rs`） |
|---|---|
| AC-015-01、02 單一／多個目錄 | `listed_directories_are_readable`；對照組 `without_flag_outside_reads_are_denied` |
| AC-015-03 無效目錄警告後繼續 | `missing_directory_warns_once_and_continues` |
| AC-015-04 `--bare` 載入 CLAUDE.md | `bare_loads_instructions_from_added_directory` |
| AC-015-05 顯示清單 | `permissions_lists_added_directories` |

另有 `config/tests/d015_add_dir.rs` 2 個測試：相對路徑、去重、無效項目、`..` 逃逸。

## 本機驗證
- `cargo check --workspace --tests`：通過。
- workspace 測試分組執行：lib／bins／examples 1269 passed；整合 735 passed、1 ignored；doc 1 passed；0 failed。
- 測試前已清除 shell 的 `ANTHROPIC_*`；未清除時 `auth::tests`、`auth_status`、`d089_thinking` 共 7 個會失敗，改動前即如此。
- `module_lint.py`：MODULE-LINT OK。

## 已知限制
acceptEdits 對 Bash fs 指令的自動放行仍只看 cwd（`additionalDirectories` 現況相同），本單未改。

**已合入：** PR #596 d0bfd74f27a1641803125e55c1ba30dfd3019316（pr_merge.py）
