**Task ID:** SA-101
**PR:** #421 https://github.com/wusung/oh-my-moda/pull/421
**分支：** SA-101-swe-20261882
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-20261882
**Head：** d799f191389bb25933102b8c538008d92754141a
**標題：** Redo insights 連續執行保留兩份時間戳副本（AC-082-02）
**開立：** task_pr.py 2026-12-20 03:09:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-101（Redo）
**分支:** SA-101-swe-20261882
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-101-swe-20261882
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-101-swe-20261882.md
**REQ:** docs/requirements/sa/REQ-082-insights-command.md
**純文件：** 否

## Commits（git log --oneline main..HEAD）
- d799f1913 SA-101: Redo insights 清理天數改讀頂層 cleanupPeriodDays（缺 checkpoint 區段時為 0 會刪掉上次副本，AC-082-02）

## 逐條對應退回原因（docs/acceptance/SA-101.md 重驗 @ ea688b711）
| # | 退回原文 | 處置 |
|---|---|---|
| 2 | AC-082-02：「copies=1（連續兩次只產生一份 timestamped 副本），未出現兩份」 | **已修**。根因：`insights` 以 `settings.checkpoint.cleanup_period_days` 當清理天數；settings 缺 `checkpoint` 區段時取 `CheckpointSettings::default()`＝0（serde 欄位預設只在區段存在時生效），每次啟動以 0 天清理，刪掉上次的副本。修正：改用頂層 `cleanupPeriodDays`（REQ-176 `retention::resolve`，未設預設 30，對齊 Claude Code）；值無法判定時不清理；`cleanup_old_reports` 遇 `days == 0` 不動作。 |
| 4 | AC-082-04：「本環境僅 66 會話 < 200，未以黑箱驗證」 | **不實作**：屬驗收環境限制（需 200+ 會話環境），非程式缺陷；`total` 不受 200 截斷已於 de368375b 修正並有單元測試 `generate_html_header_format_ac082_04`。 |

#1、#3、#5 重驗已 ✅，本 PR 未改動其行為（#3 逾期清理仍以 30 天判定 40 天前檔案）。

## 測試
- 新增整合測試 `crates/oh-my-moda-cli/tests/sa101_insights_copies.rs`：實際執行 `ommd insights` 兩次（settings `{}`），斷言 2 份 `report-*.html`。反向驗證：還原 insights.rs 後此測試 FAIL（copies 斷言，line 36），套用修正後 PASS。
- 新增單元測試：`report_retention_days_defaults_to_30_without_setting`、`report_retention_days_reads_top_level_key`、`two_runs_keep_two_timestamped_copies`。
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：insights 相關全過；非本 PR 範圍的 4 個失敗單獨重跑皆通過：`oh-my-moda-agent tool::todo`（`--test-threads=1` → `test result: ok. 6 passed`，並行時共用狀態競態，本 PR 未改 agent crate）、`plugin::install::install_command_timed_out_sets_command_failed`（`ok. 1 passed`）、`d018_input_echo`（`ok. 4 passed`），屬負載下的既有 flaky。
- `module_lint.py --base main`：MODULE-LINT OK。

## 驗收條件
- AC-082-02：清空 `~/.claude/usage-data` 後連續執行兩次 `ommd insights`，`ls ~/.claude/usage-data/report-*.html | wc -l` ≥ 2，`report.html` 為最新內容。
- 需重新 build/deploy 後由 qa 以 `tests/acceptance/SA-101.sh` 重驗。

## 範圍外發現（未修，供 lead 參考）
- `CheckpointSettings` 的 `#[derive(Default)]` 使缺區段時 `cleanup_period_days`＝0、`max_checkpoints`＝0，與 serde 欄位預設（30／100）不一致；目前 repo 內只有 insights 讀 `cleanup_period_days`，本 PR 已改為不依賴它。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #421 bfdfdf06059c12277d1b9fc5323afbfe79c35e1e（pr_merge.py）
