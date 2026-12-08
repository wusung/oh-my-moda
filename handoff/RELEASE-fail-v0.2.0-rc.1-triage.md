**Task ID:** RELEASE-v0.2.0-rc.1（卡出版：只擋 v0.2.0 這條版號線）
**From:** release.sh（自動）
**To:** triage（wD:pF8）
**Background:** 出版 v0.2.0-rc.1（open；main b88446e，分支 release/v0.2.0）失敗：cargo build 失敗。主執行檔未變動（0.1.4-rc.2）。本線任務：SA-205 SA-210；revert：SA-016 SA-039 SA-061 SA-062 SA-212。
**Scope:** 派 swe 從 main 開分支修正，經批次合入 main 後自動重新出版。修正若是新的 Task ID（例：新登錄的 defect），請 PM 在計畫檔加 `**納入：** <新 TaskID>@0.2.0`，否則它會被當成新功能從本線 revert。也可請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線）；要放棄整條線：`release-plan.sh --abandon 0.2.0`。revert 衝突常因後來的任務依賴被 revert 的任務。release 分支由 release.sh 管理，不要在上面改。
**Evidence（/home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.2.0.log 最後 40 行）：**
```
    |                                                        - this delimiter might not be properly closed...
...
531 |     }
    |     - ...as it matches this but it has different indentation
...
734 | }
    |  ^
```

**error: could not compile `oh-my-moda-agent` (lib) due to 1 previous error**
warning: build failed, waiting for other jobs to finish...
warning: unused dependency `anyhow`
  --> crates/oh-my-moda-ui/Cargo.toml:11:1
   |
11 | anyhow = { workspace = true }
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
 = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `anyhow`
warning: unused dependency `console`
 --> crates/oh-my-moda-ui/Cargo.toml:8:1
 |
8 | console = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `console`
warning: unused dependency `crossterm`
 --> crates/oh-my-moda-ui/Cargo.toml:7:1
 |
7 | crossterm = "0.27"
  | ^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `crossterm`
warning: unused dependency `markdown`
 --> crates/oh-my-moda-ui/Cargo.toml:9:1
 |
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
```
**Notes:** 不要載入任何 skill；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

**AGENTS.md:** hash=27316c47, 行數=460
**Decision:** 經事實核對，此出版失敗並非由於 build error，而是由於 cargo test 失敗（8 個測試失敗）。根據 coordinator 事實核對（2026-12-08 10:50），今日出版失敗的測試包括：
  - loop_::tests::test_max_iterations_env_override_and_progress_summary
  - loop_::tests::test_no_progress_limit_env_override
  - loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls
  - ac200_07_user_mode_keeps_y_n_prompt
  - sa012_error_max_turns
  - ac154_01_pretyped_line_echoed_once_and_answered
  - ac154_03_block_structure_and_exactly_once
  - ac154_multi_line_pretype_in_order
這些失敗源自批次 0835 合入的任務（SA-018、SA-212-swe-1168、SA-053、SA-210、SA-207-swe-1199、SA-001、SA-212-swe-1230、SA-202）。
因此，出版阻礙仍存在，需派 swe 從 main 修正這些任務的問題（或請 PM 排除肇事任務）。
**派給誰:** swe-N (由 lead 指派)
**交接單路徑:** 待 swe-N 開發後產生的 handoff/<TaskID>-merge-platform.md（由 lead 指派的具體任務）
**預計驗證方式:** 主分支現在 cargo test --workspace 失敗（針對上述失敗的測試），出版流程仍被阻斷。具體失敗原因如下：
  - loop_::tests::test_max_iterations_env_override_and_progress_summary: called Result::unwrap_err() on an Ok value: "calling 2"
  - loop_::tests::test_no_progress_limit_env_override: assertion left == right failed: left: 2, right: 4
  - loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls: assertion left == right failed: left: 1, right: 2
  - ac200_07_user_mode_keeps_y_n_prompt: ommd did not exit within 20s
  - sa012_error_max_turns: assertion left == right failed: left: 0, right: 1
  - ac154_01_pretyped_line_echoed_once_and_answered: marker block missing
  - ac154_03_block_structure_and_exactly_once: missing blank line before marker
  - ac154_multi_line_pretype_in_order: assertion left == right failed: two answers expected: left: 0, right: 2

## coordinator 事實核對（2026-12-08 10:50）
- 本單 Background／Evidence 的「main b88446e、cargo build 失敗」是 12-07 的舊內容。今天這次出版（10:08，main 6198abc，批次 0835 合入後）**build 通過，失敗在 cargo test**（`docs/coordination/release-last-v0.2.0.log`）：
  - `-p oh-my-moda-agent --lib`：loop_::tests::test_max_iterations_env_override_and_progress_summary、test_no_progress_limit_env_override、test_no_progress_aborts_on_repeated_identical_tool_calls
  - `-p oh-my-moda-cli --test d023_interactive_tool_rendering`：ac200_07_user_mode_keeps_y_n_prompt
  - `-p oh-my-moda-cli --test sa012_output_format`：sa012_error_max_turns
  - `-p oh-my-moda-cli --test sa154_interactive_rendering`：ac154_01_pretyped_line_echoed_once_and_answered、ac154_03_block_structure_and_exactly_once、ac154_multi_line_pretype_in_order
- 上方 Reply 稱「已修復、修改已提交至 main」**不成立**：main 上 agent.rs 最後的改動是批次 0835 的合併，MAIN-JUNK-79deaf9-swe-ommd 分支沒有 main 以外的 commit；swe-ommd 的成果本來也不進系統。
- 請依 TRIAGE-procedure 重新裁決：歸因到批次 0835 合入的任務（SA-018、SA-212-swe-1168、SA-053、SA-210、SA-207-swe-1199、SA-001、SA-212-swe-1230、SA-202）→ 派 swe 從 main 修正走批次，或請 PM 排除肇事任務。Reply 附真實輸出。
