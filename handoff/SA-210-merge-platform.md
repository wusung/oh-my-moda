**Task ID:** SA-210
**PR:** #489 https://github.com/wusung/oh-my-moda/pull/489
**分支：** SA-210-swe-20261952
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952
**Head：** 09785ee5cb85c0352c52f431a9d141d05ff06e91
**標題：** Redo 補 ✻ Thinking… 進度列與 Completed in 摘要，還原底部列字串
**開立：** task_pr.py 2026-12-20 19:23:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-210
**分支：** SA-210-swe-20261952
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261952

## 本次修正與原因
- 退回原因：PR #489 與 main 衝突（lead 處置：衝突在 `oh-my-moda-cli/src/render.rs`）。
- `git merge main`（不 rebase）。衝突來自 main 的 SA-203 Redo（de0c4085b）：`fixed_bottom_status` 改為 `(mode, count)`＋模式標籤，字串為 `(Shift+Tab not supported)`；本分支把同一字串改回 REQ-207 FR-207-04 字面。
- 解法：沿用 main 結構（`mode_indicator`、`goal_command.rs` 新簽名），基底字串用 FR-207-04：
  - Manual：`⏵⏵ (shift+tab to cycle) esc to interrupt N agents`（AC-207-04、scripts/lib-roles.sh 閒置判定正規式）
  - 其他模式：`<label> · (shift+tab to cycle) esc to interrupt N agents`（保留 SA-203 FR-203-05 模式標籤；SA-203.sh 2b 檢查「狀態行含 plan」仍成立）
- `sa203_redo_status_mode.rs` 兩條精確斷言同步新字面（屬解衝突必要，未改 SA-203 其他行為）。
- 前一輪 CI FAIL（scripts-e2e test_swe_facts_multi_wt）已由 3cfef490f 修正。

## 本機驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：passed 1738、failed 5。5 個失敗全是 `d060_max_tokens`（cli a/b/d、model f_moda×2），檔案與 main 相同，屬 main 既有互鎖，由 PR #514（D-060 Redo）修，不在本任務範圍（未實作，原因：屬其他任務 D-060）。
- `module_lint.py`：MODULE-LINT OK

## main..HEAD
```
09785ee5c SA-210: merge main 解 render.rs 衝突（SA-203 模式標籤＋REQ-207 FR-207-04 底部列字面）
3cfef490f SA-210: 修 scripts-e2e test_swe_facts_multi_wt 夾具漏複製 task_ids.py（main 既有缺陷，blocker_backport 新增 import task_ids）
567691127 Merge branch 'main' into SA-210-swe-20261952
a7fcc48a2 SA-210: 第五次 merge main 解衝突筆記（module-baseline 取 main 再依實際值下修）
04a757510 Merge branch 'main' into SA-210-swe-20261952
0c797648a SA-210: merge main 解衝突（module-baseline.json loop_.rs run／run_streaming 取合併後實際值 128／205，process_tool_call 取 main 119）
8573ed092 Merge branch 'main' into SA-210-swe-20261952
7cf31be45 SA-210: merge main 解衝突（interactive.rs 保留 D-064 block_unset_turn 於 thinking_status::begin_turn 之前）
691ca7a93 Merge branch 'main' into SA-210-swe-20261952
44534c5a0 SA-210: merge main 解衝突（loop_.rs 取 main debug_tools::announce＋本分支 ThinkingIndicator；module-baseline 下修為實際值）
f511807a4 Merge branch 'main' into SA-210-swe-20261952
49a93ab3a SA-210: merge main 解衝突（module-baseline.json loop_.rs 取合併後實際值 1263）
7543fc5ed SA-210: merge main 解衝突（interactive.rs 保留 SA-118 goal_loop::run_turn＋FR-207-05/06 begin_turn／print_completed）
c829171fd SA-210: Redo 補 ✻ Thinking… 進度列與 Completed in 摘要，還原底部列字串
```

## 驗收條件
- AC-207-04：底部列 `⏵⏵ (shift+tab to cycle) esc to interrupt N agents`
- AC-207-05／06：`✻ Thinking… (<時間> · ↓ <tokens> tokens)` 進度列與 `Completed in <時間>` 摘要（非 TTY 不印）
- AC-207-03／09：輸入提示符 ASCII `> `
- AC-203-07：Shift+Tab 未支援由 docs 說明

🤖 Generated with [Claude Code](https://claude.com/claude-code)
