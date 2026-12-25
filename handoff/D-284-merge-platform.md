**Task ID:** D-284
**PR:** #813 https://github.com/wusung/oh-my-moda/pull/813
**分支：** D-284-swe-20262418
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**Head：** 0107ebb7b65fff0515da7c40787cbda0bcd9e7d9
**標題：** D-284／D-285: 子代理的 worktree 進入不改主 session 目錄，結果冒泡到主 TUI
**開立：** task_pr.py 2026-12-25 12:36:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-284
**分支：** D-284-swe-20262418
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**退回來源：** handoff/D-284-verify-fail.md 最後一段「重驗：PR #813 CI FAIL（run 51694998185）（head 554d48721）」（job=lint）
**原交接單：** handoff/D-284-swe-20262418.md 之前的派工單（見 handoff/ 目錄）

## 本次修正（第 4 輪，CI lint）
- 原因：module_lint 的 `streaming.rs::run_streaming` 實測 188 > 基準 187；`scripts/module-baseline.json` 分支版本為 906／190／445（main 為 898／187／444），基準只能下修，不得調高。
- 修正 1：分支與 main 同步（`git merge main`，無衝突）。
- 修正 2：`oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs` 新增 `tool_events_visible()`（`render_tool_events && !suppress_spinner`）；`loop_/streaming.rs` 的 spinner 與 render_assistant_text 條件改呼叫該方法，`run_streaming` 由 188 行降為 187 行，行為不變。
- 修正 3：`scripts/module-baseline.json` 以 `--write-baseline` 依實測下修（`loop_.rs::run` 117→116、`interactive.rs::interactive_loop` 213→204）。
- 本地驗證：`python3 -I scripts/py/module_lint.py --base main` → `MODULE-LINT OK 1031`；`cargo check --workspace --tests` → Finished（僅既有 warning）；`cargo test --workspace --no-fail-fast` → exit 0，全部 test result 加總 passed=4639、failed=0。

## 已實作（前幾輪，維持不變）
- 第 1 輪：環境區塊 cwd／branch／dirty 改讀執行單元目錄（`exec_cwd::current()`）。
- 第 2 輪：hook 子行程與 /code-review 改讀執行單元目錄。
- 第 3 輪：子代理沿用的 worktree 降為 `Entry::Existing`，不得移除主 session 建立的 worktree（`scope_unit`）；新增測試 `test_subagent_cannot_remove_worktree_created_by_main_session`。

## 未做項目（逐條說明）
- `oh-my-moda-agent` 內 `code_conventions/prompt.rs:141` 等仍讀行程目錄的每回合系統提示來源：不在退回檔範圍，本 PR 不修；需另開任務。
- 驗收 #7a／#7b（`.worktreeinclude` 複製）：屬 SA-189，未在本 PR，不實作。

## 驗收條件
- 依 handoff/D-284-merge-platform.md 原 PR 說明與 handoff/D-284-verify-fail.md 各輪退回項目；本輪對應 CI lint（module_lint）通過。

## 提交
