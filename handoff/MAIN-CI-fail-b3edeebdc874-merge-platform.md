**Task ID:** MAIN-CI-fail-b3edeebdc874
**PR:** #513 https://github.com/wusung/oh-my-moda/pull/513
**分支：** MAIN-CI-fail-b3edeebdc874-swe-20262007
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007
**Head：** b3d7c5971cc1ac402134e291072a5c31a3eb6c83
**標題：** MAIN-CI-fail-b3edeebdc874: 整合測試補設 OMMD_MODEL（對齊 D-064）
**開立：** task_pr.py 2026-12-20 16:08:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** MAIN-CI-fail-b3edeebdc874
**分支：** MAIN-CI-fail-b3edeebdc874-swe-20262007
**worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007

## 修正與原因
main CI（run 50597462531，commit b3edeebdc874）14 個測試 FAIL，皆為 `no model configured`。D-064（#497）起未設模型不送請求，與其平行合入的 SA-104／SA-133／SA-202 整合測試未設模型。本 PR 只改測試，在啟動 ommd 的 Command 補 `OMMD_MODEL=moda`（與 D-064 對其他測試的做法相同）：
- `sa104_background_flow.rs`：`Env::cmd()` 共用 builder 補設（涵蓋 bg_session_records_output_and_attach_resumes）
- `sa133_unchecked_action.rs`：`run_print()` 補設（涵蓋 5 個 sa133_*）；`envs` 參數無覆寫 OMMD_MODEL，斷言不受影響
- `sa202.rs`：ac202_01_tools_line_printed_once_per_turn_and_sorted、ac202_03_04 補設（ac202_01_debug_prints… 原已設定）
- `sa202_interactive_tools.rs`：pty 互動 envs 與 print 路徑兩處補設

無測試在驗「未設模型」或依賴 stub 模型名，故全部採同一設法。未改 `common::with_mock_env`（避免影響 d064_default_model 等驗未設模型的測試）。

## 未做（非本單範圍）
- `d060_max_tokens`（cli 3＋model 2，共 5 個）仍 FAIL：依 lead 分工由 D-060 Redo（swe-20262003）修，本單不碰。
- 不 backport：SA-104／SA-133／SA-202 歸 v0.9.0。

## 驗證
- `cargo test -p oh-my-moda-cli --test sa104_background_flow --test sa133_unchecked_action --test sa202 --test sa202_interactive_tools`：3 passed／5 passed／3 passed／1 passed，0 failed（目標 9 個全綠）
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：125 個 test binary ok；僅 `d060_max_tokens` 兩支 FAILED（3＋2，非本單範圍）

## Commits
b3d7c5971 MAIN-CI-fail-b3edeebdc874: sa104/sa133/sa202 整合測試補設 OMMD_MODEL（對齊 D-064 未設模型不送請求）

## 驗收條件
- 上述 9 個測試轉綠；只改測試，不改實作，不動 d060_max_tokens.rs

🤖 Generated with [Claude Code](https://claude.com/claude-code)
