**Task ID:** D-246
**PR:** #883 https://github.com/wusung/oh-my-moda/pull/883
**分支：** D-246-swe-20262508
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-20262508
**Head：** d0cc7d9bae0be698cf12aba85e1e81797f09bb0f
**標題：** 修正 ommd keybindings 與 vim 誤導輸出（FR-077-11 / FR-078 分批建議）
**開立：** task_pr.py 2026-12-27 06:35:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-246
Branch: D-246-swe-20262508
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-20262508
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/D-246-swe-20262508.md

git log --oneline main..HEAD:
9938e0e01 D-246: 修正 ommd keybindings 與 vim 誤導輸出；補單元測試
d0cc7d9ba D-246: 記錄 commit hash 於 D-246.md

改動：
- crates/oh-my-moda-cli/src/commands/vim.rs：`ommd vim --enable/--disable` 改為呼叫 vim_enable_message()/vim_disable_message()，不宣稱改變會話（FR-077-11）。
- crates/oh-my-moda-cli/src/commands/vim/tests.rs：新增兩個測試驗證訊息不含「本會話」/「生效」。
- crates/oh-my-moda-config/src/settings/keybindings/tests.rs：新增 test_report_states_bindings_not_yet_applied_to_input，驗證報告不顯示 "changes apply without restart"、含 "verifiable but not yet applied to input"。
- docs/notes/swe/D-246.md：建立任務筆記（外層 docs/notes/swe/，依 REFAC-docs 規則）。

驗收條件：
- cargo check --workspace --tests：通過（僅既有警告，無錯誤）。
- cargo test -p oh-my-moda-cli --lib：219 passed，0 failed，3 ignored。
- cargo test -p oh-my-moda-config --lib settings::keybindings：37 passed，0 failed。
- module_lint.py：此 worktree 未提供，跳過。
- AC-077-01～10、AC-078-01～14 的 PTY 送鍵驗收：需上層輸入引擎（REQ-285/SA-303 等）合入後才可實測，本分支僅做 CLI 層訊息修正與單元測試，不以 `ommd vim` / `ommd keybindings` 的輸出代替 PTY 驗收，不以 SKIP 判定通過。

TASKPR OPEN
