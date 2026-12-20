**Task ID:** D-060
**PR:** #487 https://github.com/wusung/oh-my-moda/pull/487
**分支：** D-060-swe-20261951
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20261951
**Head：** 262e6ac7dacc4eaa9655419aba4c82b6e1f37113
**標題：** D-060: 主迴圈 max_tokens 預設 32000、相容 CLAUDE_CODE_MAX_OUTPUT_TOKENS
**開立：** task_pr.py 2026-12-20 12:49:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-060
**分支：** D-060-swe-20261951
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20261951

## 本次修正（退回原因：與 main 衝突）
- `git merge main`（不 rebase）。衝突僅 `crates/oh-my-moda-model/src/anthropic.rs` 的 `AnthropicModel::generate`：main 改為委派 `generate_with_events`（串流）。取 main 側；`generate_with_events` 的 payload 已用 `resolve_max_tokens(self.default_max_tokens)`，故非串流與串流兩條路徑皆套用 D-060 優先序與 32000 預設。
- 筆記：`docs/notes/swe/D-060.md`。

## Commits（main..HEAD）
```
0805250b8 D-060: merge main 解 anthropic.rs 衝突（generate 改委派 generate_with_events，max_tokens 經 resolve_max_tokens）
61eb29946 D-060: 主迴圈 max_tokens 預設 32000、相容 CLAUDE_CODE_MAX_OUTPUT_TOKENS
```

## 裁決對照（驗收條件）

| 裁決 | 實作 | 測試 |
|---|---|---|
| 1 預設 32000 | `crates/oh-my-moda-model/src/max_tokens.rs` `DEFAULT_MAX_TOKENS`；`anthropic.rs` `default_max_tokens` | model `a_default_is_32000`；cli `a_cli_default_is_32000` |
| 2 優先序 `--max-tokens` > `OMMD_MAX_TOKENS` > `CLAUDE_CODE_MAX_OUTPUT_TOKENS` > 預設；僅 ≥1 整數 | `max_tokens.rs` `resolve_max_tokens`；`anthropic.rs` `generate_with_events` payload | `b_claude_code_max_output_tokens_used`、`c_ommd_max_tokens_wins_over_claude_code`、`e_invalid_claude_code_value_ignored`、`e_invalid_ommd_falls_through_to_claude_code`；cli `b_cli_claude_code_max_output_tokens`、`d_cli_flag_wins_over_both_env_vars` |
| 3 moda.rs 同一函式同一優先序 | `moda.rs` | `f_moda_default_is_32000`、`f_moda_claude_code_max_output_tokens_used` |
| 4 critique 不動 | `critique.rs` 未改 | `critique_style_default_still_overridable` |
| 5 文件註解更新 | `anthropic.rs` doc comment | — |

## 驗證（merge 後）
- `cargo check --workspace --tests` OK。
- `cargo test --workspace --no-fail-fast` exit 0，116 組 test result 全 0 failed；上表 13 個 D-060 測試皆 ok。
- `module_lint.py`：MODULE-LINT OK 409。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #487 837dc2c1d72588c9998fe1242fcff8eca9ddab48（pr_merge.py）
