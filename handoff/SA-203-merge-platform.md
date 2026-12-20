**Task ID:** SA-203
**PR:** #493 https://github.com/wusung/oh-my-moda/pull/493
**分支：** SA-203-swe-20261963
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20261963
**Head：** 4144142e988352ddeff5421e8eac8012e6b486b2
**標題：** Redo --help 補 plan mode 說明、/plan 文案對齊 CC
**開立：** task_pr.py 2026-12-20 12:18:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-203（Redo）
**Branch:** SA-203-swe-20261963
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-203-swe-20261963
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-203-swe-20261963.md

## Commits (main..HEAD)
- 4144142e9 SA-203: Redo --help 補 PLAN MODE 段落；/plan 文案對齊 CC「Enabled plan mode」

## 現況核對（修正前）
- PM 2026-12-18 的 FAIL 沿用 deploy 6444bde 的舊證據。前一輪 Redo（PR #287 / bf4915365）已合入，且含在 v0.8.0-rc.1～rc.9。
- 用 rc.9 實測：`--permission-mode plan` 已被接受（help 列出 `manual (default), plan, accept, auto`）；`ommd /plan` 可真正切換；但 `ommd --help` 沒有 `/plan`、`ExitPlanMode`、`Shift+Tab`。

## 逐條對應退回原因
| 退回條件 | 修正 |
|---|---|
| #2「/plan 指令不存在於幫助中」 | `--help` 新增 `PLAN MODE (REQ-203)` 段落，列出 `/plan`（plan ↔ manual 切換）；`/plan` 輸出改成 CC 文案 `Enabled plan mode. …`／`Exited plan mode. …`，腳本比對 `plan mode` 即可命中 |
| #4「ExitPlanMode 工具不存在於幫助中」 | 同一段落說明 EnterPlanMode／ExitPlanMode、tool_input `{"plan": string}`、hook matcher、plansDirectory（0700/0600）、accept-auto／accept-manual／keep-planning |
| #6「--permission-mode plan 旗標不被識別」 | main 已實作（rc.9 實測接受此旗標，沒有 `unexpected argument`），本輪不改程式碼。本機沒有 API key，`-p` 回 `no API key configured`，屬環境問題 |
| #7（AC-203-07）「--help／docs 明示 Shift+Tab 未支援」 | `--help` 補上 `Shift+Tab mode cycling is not supported (AC-203-07)` |

## 驗收腳本缺陷（請 qa／lead 修正，本 PR 不迎合）
- `tests/acceptance/SA-203.sh` #4：先 `grep -i 'exitplanmode'`，再用區分大小寫的 `grep -q 'exitplanmode'`，永遠比對不到工具名 `ExitPlanMode`，應改為 `grep -qi`。
- #6：`head -5` 會被 stderr warning 佔滿，而且要模型回顯 "test plan" 才 PASS。應改為檢查退出碼 0、沒有 `unexpected argument`、沙盒 `git status` 乾淨。

## 測試
- 新增 `crates/oh-my-moda-cli/tests/sa203_plan_mode_help.rs`（2 tests，PASS）
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：passed 1548、failed 2。失敗的是 `sa201_paste_collapse` 兩個 PTY 測試（`prompt never appeared; output: ""`，全套負載下逾時），單獨重跑 `test result: ok. 4 passed; 0 failed`
- `module_lint.py`：MODULE-LINT OK

## 驗收條件
AC-203-01～09（REQ-203-plan-mode.md）。#3、#5 需要互動與模型參與，維持原本的 ⏭ 理由。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #493 43fe6a071572d0b548153948fa6bd49ea3ba4de2（pr_merge.py）
