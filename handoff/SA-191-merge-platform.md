**Task ID:** SA-191
**PR:** #943 https://github.com/wusung/oh-my-moda/pull/943
**分支：** SA-191-swe-20262570
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262570
**Head：** a502837865b142be4b521861a6cba3a55358ca0c
**標題：** SA-191: Bash 工具記憶體上限（第 3 段）
**開立：** task_pr.py 2026-12-29 05:41:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

SA-191 第 3 段：以 systemd cgroup 限制 Bash 命令的記憶體，同一會話的所有命令共用一個上限（FR-191-10、FR-191-11、NFR-191-05、AC-191-09、AC-191-10）。預設不限制；設定 `CLAUDE_CODE_TOOL_MEMORY_LIMIT` 才啟用。

## 實作

- `tool/bash/memory_limit.rs`：會話狀態、一次性探測、`launcher(program)`、`end_session()`（只做一次）、`disabled_reason()`。
- `tool/bash/memory_limit/linux.rs`：每個會話一個 slice（`ommd_tool_<pid>_<rand>.slice`，不含 `-`），上限以 `set-property --runtime` 設在 slice，`MemorySwapMax=0`；scope 以 `--property=OOMPolicy=continue` 啟動；清理舊 slice 與會話結束時 `stop`＋`revert`。
- `tool/bash/memory_limit/parse.rs`：上限與排除清單的純函式解析。
- 插入點：`tool/sandbox/bwrap.rs` `prepare` 與 `tool/sandbox.rs` `shell_command` 無沙箱路徑；後者以 `config::shell::add_command_args` 只加參數。

## 測試對應

| 驗收 | 測試 | 說明 |
|---|---|---|
| V1 | `sa191_seg3_memory::v1_foreground_and_background_over_limit_are_killed` | 需要真的 `systemd-run --user`；不支援時印 `SKIPPED（未驗證）` |
| V2 | `sa191_seg3_memory::v2_two_commands_share_one_limit` | 同上；各 20M，合計超過上限 |
| V3 | `sa191_seg3_memory::v3_failing_systemd_run_runs_command_once_and_reports_reason` | stub `systemd-run` |
| V4、V5 | `tool/bash/memory_limit/parse/tests.rs` | 單元測試 |
| V6 | `sa191_seg3_memory::v6_output_matches_unlimited_and_nothing_survives_exit` | 同 V1，需要 systemd |
| V7 | `sa191_seg3_memory::v7_without_limit_systemd_run_is_never_called` | stub |

V1、V2、V6 的實際效果由 lead 以 CI 產出的執行檔在本機驗證。

## 其他

- `ff2606a34`：`TEST_LOCK` 移到 `tool/bash/tasks.rs`（`#[cfg(test)] pub(crate)`），讀寫 `BACKGROUND_TASKS` 的測試共用一把鎖。原因：`cargo test` 同行程並行時，`moved_command_expires_…` 會被其他測試清空註冊表而失敗；只改測試與可見度，斷言與產品邏輯未改。
- 與 `main` 的衝突只在 `docs/notes/swe/SA-191.md`（第 2 段與第 3 段筆記並存，第 2 段在前）。
- 已知限制見 `docs/usage.md`：被訊號終止的 ommd 不會停止 slice，由下次啟用上限的會話清理；shell 本身與後續命令會繼續執行。

## 測試

- `quick_test check`：agent、config、cli 皆 QUICK PASS；`module_lint.py` OK。
- GitHub：
  - `test oh-my-moda-agent --lib memory_limit`：QUICK PASS（16 passed） https://github.com/wusung/oh-my-moda/actions/runs/52389258002
  - `test oh-my-moda-agent --lib bash`：QUICK PASS（102 passed） https://github.com/wusung/oh-my-moda/actions/runs/52389539100
  - `test oh-my-moda-agent sa191_`：QUICK PASS（25 passed） https://github.com/wusung/oh-my-moda/actions/runs/52389881016
  - `test oh-my-moda-cli sa191_`：QUICK PASS（11 passed） https://github.com/wusung/oh-my-moda/actions/runs/52391172391

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #943 078123491985ca6c7f5f92443f39756a24386f43（pr_merge.py）
