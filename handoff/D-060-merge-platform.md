**Task ID:** D-060
**PR:** #487 https://github.com/wusung/oh-my-moda/pull/487
**分支：** D-060-swe-20261951
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20261951
**Head：** 61eb29946185f2a097f8a7183139bb3c9ffbe358
**標題：** D-060: 主迴圈 max_tokens 預設 32000、相容 CLAUDE_CODE_MAX_OUTPUT_TOKENS
**開立：** task_pr.py 2026-12-20 11:17:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 裁決對照

| 裁決 | 實作（檔案:行號） | 測試 |
|---|---|---|
| 1 預設 32000（模型層無各模型輸出上限欄位，固定 32000） | `crates/oh-my-moda-model/src/max_tokens.rs:7` `DEFAULT_MAX_TOKENS`；`anthropic.rs:249` | model `a_default_is_32000`；cli `a_cli_default_is_32000` |
| 2 優先序 `--max-tokens` > `OMMD_MAX_TOKENS` > `CLAUDE_CODE_MAX_OUTPUT_TOKENS` > 預設；僅 ≥1 整數 | `max_tokens.rs:10` `resolve_max_tokens`（共用）；`anthropic.rs:396`、`:426` | model `b_claude_code_max_output_tokens_used`、`c_ommd_max_tokens_wins_over_claude_code`、`e_invalid_claude_code_value_ignored`（abc／0）、`e_invalid_ommd_falls_through_to_claude_code`；cli `b_cli_claude_code_max_output_tokens`、`d_cli_flag_wins_over_both_env_vars` |
| 3 moda.rs 同一函式同一優先序 | `moda.rs:103` | `f_moda_default_is_32000`、`f_moda_claude_code_max_output_tokens_used` |
| 4 critique 不動（`with_default_max_tokens(16384)` 仍生效，環境變數經共用函式優先） | `critique.rs` 未改 | `critique_style_default_still_overridable` |
| 5 文件註解更新 | `anthropic.rs:210-211`、`:253` | — |

## moda.rs 行為
- 改前：只有 `OMMD_MAX_TOKENS` 有效時送 `max_tokens`，未設定則不送（由伺服器端預設決定）。
- 改後：一律送 `max_tokens`＝`resolve_max_tokens(32000)`，與 anthropic 路徑一致。

## 驗證
- 舊碼上 model 端 (a)(b)(e)(f) 6 個測試 FAIL（anthropic 送 4096、moda 不送），新碼全過。
- `cargo check --workspace --tests` OK；`cargo test --workspace --no-fail-fast` exit 0（109 組 test result，0 failed）；`module_lint.py` MODULE-LINT OK（anthropic.rs 變小）。
- 環境變數測試：model 端以 `ENV_LOCK` 序列化；cli 端各自子程序。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
