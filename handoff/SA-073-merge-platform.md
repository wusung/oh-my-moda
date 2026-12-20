**Task ID:** SA-073
**PR:** #516 https://github.com/wusung/oh-my-moda/pull/516
**分支：** SA-073-swe-20262015
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20262015
**Head：** 63e47accea4b023e74a038341d094ce3d83c56e9
**標題：** Redo --max-tokens 空白分隔負值進入值驗證（AC-015-02）
**開立：** task_pr.py 2026-12-20 16:50:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-073（Redo）
**分支:** SA-073-swe-20262015
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20262015
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-073-swe-20262015.md
**REQ:** oh-my-moda/docs/requirements/sa/REQ-015-max-tokens.md（交接單誤引 REQ-015-add-dir，依 backlog Notes 以 max-tokens 為準）

## commits（main..HEAD）
```
63e47acce SA-073: Redo --max-tokens 接受空白分隔負值並進入值驗證（AC-015-02）
```

## 退回原因 → 修正
| 退回條件 | 原文 | 修正 |
|---|---|---|
| AC-015-02 ❌（rc.11 重驗，PM 判定 2026-12-20 16:20） | `--max-tokens -5`（空白分隔）得 clap `unexpected argument '-5'`、rc=2，未出 `Error: invalid max-tokens value` | `crates/oh-my-moda-cli/src/args.rs` 的 `max_tokens` 加 `allow_negative_numbers = true`，`-5` 作為值交給既有 `apply_max_tokens` 驗證 → `Error: invalid max-tokens value`、exit 1 |
| AC-015-01 ✅ | 重驗已通過 | 未改動 |

只接受負「數字」，`--max-tokens --print` 這類旗標仍不會被當成值吃掉（不用 `allow_hyphen_values`）。

## 測試
- 新增 `crates/oh-my-moda-cli/tests/sa073_max_tokens_invalid.rs`：`-5`（空白分隔）、`=-5`、`0`、`abc`、`1.5`、`-1.5` 皆非零退出且輸出 `Error: invalid max-tokens value` → `test result: ok. 2 passed; 0 failed`
- `cargo check --workspace --tests`：通過
- `scripts/py/module_lint.py`：`MODULE-LINT OK 442`
- `cargo test --workspace --no-fail-fast`：122 個目標 ok；7 個目標失敗 —— `oh-my-moda-cli`：d057_print_permission_mode、d060_max_tokens、sa104_background_flow、sa133_unchecked_action、sa202、sa202_interactive_tools；`oh-my-moda-model`：d060_max_tokens。**已在未修改的 main 程式碼上重跑，失敗數逐一相同**（例 d060 `0 passed; 3 failed`），stderr 為 `ommd: no model configured, and the list of available models could not be fetched`，源自 D-064（452c795f8）。屬既有問題、非本任務範圍，未修改，由 lead 另行處理。

## 未做事項
- PM 疑點：`--print "<值>"` deprecated 警告寫「removal planned for 0.3.0」已過時——PM 註明「屬共通文字問題，另行處理，不計入本項」，未實作。

## 驗收條件
- AC-015-01：`ommd --max-tokens 50 --print "test"` → 請求 `max_tokens=50`，exit 0
- AC-015-02：`ommd --max-tokens -5 --print "test"` → `Error: invalid max-tokens value`，exit 非 0

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #516 849e4a9cdec4c6fad135a7d638f05efea1ad8040（pr_merge.py）
