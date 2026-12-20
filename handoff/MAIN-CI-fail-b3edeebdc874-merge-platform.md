**Task ID:** MAIN-CI-fail-b3edeebdc874
**PR:** #513 https://github.com/wusung/oh-my-moda/pull/513
**分支：** MAIN-CI-fail-b3edeebdc874-swe-20262007
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007
**Head：** d4996a03df4720d28ac1f0f8f577277976e09122
**標題：** MAIN-CI-fail-b3edeebdc874: 整合測試補設 OMMD_MODEL（對齊 D-064）
**開立：** task_pr.py 2026-12-20 17:45:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** MAIN-CI-fail-b3edeebdc874
**分支：** MAIN-CI-fail-b3edeebdc874-swe-20262007
**worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-b3edeebdc874-swe-20262007

## 修正與原因
main CI（run 50597462531，commit b3edeebdc874）測試 FAIL，皆為 `no model configured`。D-064（#497）起未設模型不送請求，與其平行合入的 SA-104／SA-133／SA-202／D-057 整合測試未設模型。本 PR 只改測試，在啟動 ommd 的 Command 補 `OMMD_MODEL=moda`：
- `sa104_background_flow.rs`：`Env::cmd()` 共用 builder 補設
- `sa133_unchecked_action.rs`：`run_print()` 補設（涵蓋 5 個 sa133_*）
- `sa202.rs`：ac202_01_tools_line_printed_once_per_turn_and_sorted、ac202_03_04 補設
- `sa202_interactive_tools.rs`：pty 互動 envs 與 print 路徑兩處補設
- **追加（lead 2026-12-20）**：merge main 帶進 D-057（#476）的 `d057_print_permission_mode.rs`，在唯一一處 `.env("OMMD_AUTH_TOKEN", "test-fake-token")` 後加 `.env("OMMD_MODEL", "moda") // D-064：未設模型不送請求`（與 triage backport 逐字相同，共 1 處）

無測試在驗「未設模型」或依賴 stub 模型名。未改 `common::with_mock_env`、未改實作。

## 未做（非本單範圍）
- `d060_max_tokens`（cli 3＋model 2，共 5 個）仍 FAIL：依 lead 分工由 D-060 Redo（PR #514）修，本單不碰。
- 不 backport：SA-104／SA-133／SA-202 歸 v0.9.0。

## 驗證
- `cargo test -p oh-my-moda-cli --test d057_print_permission_mode --test sa104_background_flow --test sa133_unchecked_action --test sa202 --test sa202_interactive_tools`：4／3／5／3／1 passed，0 failed
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：126 個 test result ok；僅 `d060_max_tokens` 兩支 FAILED（3＋2，非本單範圍）

## Commits
f114bd1f9 MAIN-CI-fail-b3edeebdc874: d057_print_permission_mode 補設 OMMD_MODEL（D-064 未設模型不送請求）
d39ed81a2 Merge branch 'main' into MAIN-CI-fail-b3edeebdc874-swe-20262007
b3d7c5971 MAIN-CI-fail-b3edeebdc874: sa104/sa133/sa202 整合測試補設 OMMD_MODEL（對齊 D-064 未設模型不送請求）

## 驗收條件
- sa104／sa133／sa202／sa202_interactive_tools 9 個＋d057_print_permission_mode 4 個轉綠；只改測試，不改實作，不動 d060_max_tokens.rs

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #513 7cd62c69148407d83e2265e41d7818415d7ac66a（pr_merge.py）
