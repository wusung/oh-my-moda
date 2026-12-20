**Task ID:** D-051
**PR:** #459 https://github.com/wusung/oh-my-moda/pull/459
**分支：** D-051-swe-20261919
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-051-swe-20261919
**Head：** 01c0de7704b8e00a624c77a1d75ecc375abd1dc2
**標題：** D-051: Bash 逾時終止整個行程群組
**開立：** task_pr.py 2026-12-20 08:30:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-051: Bash 逾時終止整個行程群組

- **Task ID:** D-051
- **分支:** D-051-swe-20261919
- **Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-051-swe-20261919
- **交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-051-swe-20261919.md

### Commits (`git log --oneline main..HEAD`)
```
01c0de770 D-051: Bash 逾時終止整個行程群組（killpg），孫程序不再成孤兒
```

### 改動
| 檔案 | 原因 |
|---|---|
| `oh-my-moda/crates/oh-my-moda-agent/src/tool/bash/proc_group.rs`（新） | Unix：spawn 前 `process_group(0)`；逾時／I/O 錯誤時 `killpg(SIGTERM)` → 2 秒寬限（`try_wait` 回收 sh、`killpg(pgid,0)` 查群組）→ `killpg(SIGKILL)` → `wait`。future 被 drop 時 `TreeGuard::drop` 只送 SIGKILL（不 sleep）。Windows：`taskkill /T /F /PID`。 |
| `oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs` | 只改呼叫點，改用 `proc_group::output_with_timeout`；179 → 170 行，baseline 內測試區塊未動。 |
| `oh-my-moda/crates/oh-my-moda-agent/tests/d051_bash_timeout_kills_tree.rs`（新） | 回歸測試（unix）：逾時後孫程序 `kill(pid,0)` 回 ESRCH；正常指令的 stdout／stderr／結束碼不變。 |

### 驗收條件
1. 逾時後孫程序不存在：`timeout_kills_grandchild` 通過；以舊版 bash.rs 跑同一測試會失敗（`grandchild pid … still alive after timeout`）。
2. 正常指令行為不變：`normal_command_output_and_status_unchanged`、`bash_shell_test`（8 個）、`tool::bash::tests` 全部通過。
3. Windows 可編譯：`cargo check -p oh-my-moda-agent --target x86_64-pc-windows-gnu` 通過。

### 本機驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：1421 通過、1 失敗（跑兩輪，每輪失敗的是不同的無關測試：`d018_pretyped_input_not_double_echoed`，負載約 25 時 PTY 20 秒逾時；`plugin::install::tests::install_command_exit_zero_no_stderr_both_false`。兩者單獨重跑都通過，都不涉及 bash tool）
- `module_lint.py`：`MODULE-LINT OK 363`

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #459 86b190b29d3e48afc8e65b581c735fa051103d3e（pr_merge.py）
