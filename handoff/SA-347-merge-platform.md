**Task ID:** SA-347
**PR:** #959 https://github.com/wusung/oh-my-moda/pull/959
**分支：** SA-347-swe-20262592
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-347-swe-20262592
**Head：** 6113ab7099c40e7e59cd585a53fc032fae726cbf
**標題：** SA-347: 自動壓縮改用模型摘要（REQ-310 批次 2a）
**開立：** task_pr.py 2026-12-29 11:05:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

REQ-310 批次 2a：自動壓縮改走 `/compact` 的模型摘要流程，回合開始與回合中途都檢查；用量與窗口採端點回報值；門檻與關閉方式依 REQ-310 FR-310-04～10、15～17、23、24。

## 行為變更（v0.12.0 起）

- **自動壓縮改為模型摘要**：不再把較舊的訊息換成一行說明；摘要成功寫入會話紀錄後才換掉對話，失敗時對話與紀錄不變、該回合以錯誤結束。
- **預設門檻改變**：預設 `auto`（整個上下文窗口，原為 50%）；門檻 `max(有效視窗 − 33,000, 有效視窗 × 70%)`（窗口 200,000 → 167,000）。使用者明確設定的 `50%` 仍有效。
- **用量與窗口**：用量採最後一則回報 assistant＋之後的估算；窗口採端點回報值，取不到為 128,000。狀態列分母為有效視窗。
- **關閉**：頂層 `autoCompactEnabled: false`、`DISABLE_AUTO_COMPACT`、`DISABLE_COMPACT`（後者同時關閉 `/compact`，回 `/compact isn't available in this environment.`）、`0`／`disabled`。
- **反覆壓縮**：同一回合連續 3 次停止，訊息 `Autocompact is thrashing:`，`-p` 結束碼 1。
- **摘要超限**：第一次超過窗口才縮短；超限後每次丟到前一次大小的一半（只對歷史）；可丟完仍超限時照樣送出，3 次超限或無可丟 → `CannotReduce`。有丟棄時 stderr 印一行。
- **指示檔重新載入**：壓縮成功後，下一次請求使用磁碟上的新 AGENTS.md（`--bare` 只讀 `--add-dir`）。system prompt 改為分段保存，一般組出的位元組不變。
- **`-p` 的 result** 計入摘要請求的用量。
- **stream-json**：自動壓縮送出與 `/compact` 相同的四個事件，`trigger` 為 `auto`。
- **刪除**：舊的 `autocompact.rs` 與 `no summary kept` 提示。

## 改動的既有測試

- `resume.rs`：`print_autocompact_runs_summary_then_main_request`、`interactive_autocompact_runs_summary_before_reply`（原 `*_notice_exact_counts`，提示已刪除，改驗摘要流程）。
- `d243_statusline_context.rs`：新增 `c2_auto_window_is_the_whole_endpoint_window`；`c3_no_usage_between_compaction_and_the_next_reply` 改為摘要流程（主請求被拒後沒有用量，下一回合恢復）；新增 `c3_compaction_summary_does_not_replace_the_last_reply`。
- `commands/autocompact` 與 `setup.rs` 的「預設 50%」文字改為整個窗口。

## 被刪的 `autocompact/tests.rs` 對應

| 舊測試 | 新測試 |
|---|---|
| parse_autocompact_* | `autocompact_window/tests.rs`；`compact/auto/tests.rs::window_setting_maps_off_auto_and_invalid` |
| threshold_follows_context_window | `compact/auto/tests.rs::threshold_matches_fr_310_07`；`sa347_autocompact::percent_window_uses_effective_window_for_threshold` |
| off_never_compacts_and_flags_full_window | `sa347_autocompact::auto_compact_enabled_false_*`、`disable_auto_compact_env_*`、`disable_compact_env_*` |
| percent_window_compacts_at_threshold | `sa347_autocompact::percent_window_uses_effective_window_for_threshold` |
| generation/history/tool_call tokens | `compact/auto/tests.rs::measure_*` |
| compress_history_* | 刪除；`compact/tests.rs` 的 pre_trim／overflow 系列取代 |
| apply_autocompact_* | `sa347_autocompact::turn_start_threshold_166k_*`；`sa347_autocompact_loop::streaming_turn_*` |
| autocompact_removed_exact_* | `resume::print_autocompact_runs_summary_then_main_request`、`resume::interactive_autocompact_runs_summary_before_reply` |
| off_full_notice_mentions_available_commands | 刪除（提示已刪除） |

## 測試結果（commit `6113ab709`，GitHub）

- cli `sa347_`：30 passed（run 52437373022）
- cli `sa355_`：22 passed（run 52437619442）
- cli `d243_`：15 passed（run 52435430403，前一個 commit）
- cli `resume`：64 passed（run 52435684339，前一個 commit）
- cli `statusline`：22 passed（run 52434961651，前一個 commit）
- agent `sa347_`：2 passed（run 52435949503，前一個 commit）
- agent `--lib compact`：48 passed（run 52437139541）
- agent `--lib agent::tests`：23 passed（run 52437843587）

主要 commit：`9ecc48aef`、`7e3bc1dd5`、`a2af52782`、`b631a2531`、`e6a2d27d5`、`9914339e8`、`209c2b7d6`、`7a5748c61`、`f638d1ba5`，合併 `6de5ee833`、`6113ab709`。

## 未涵蓋

- **批次 2b**（`/context` 的窗口、`/compact` 以外的提示文字、取消 32,000 歷史預算）：另開單。2a 仍保留 32,000 預算，要送出較長的歷史需設 `OMMD_HISTORY_BUDGET`。
- **D-316（既有缺陷）**：`--no-session-persistence` 沒有會話紀錄，因此不會自動壓縮。另單處理，本 PR 不修。
- **中途通知不入紀錄**：背景任務停止通知與 Stop hook reason 不寫入會話紀錄（已記入筆記）。
- 其他批次（3～7）不在本 PR。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #959 6fe5bbe019d9adbe1628e8234fd109ae8c374c88（pr_merge.py）
