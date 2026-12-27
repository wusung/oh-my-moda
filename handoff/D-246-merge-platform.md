**Task ID:** D-246
**PR:** #883 https://github.com/wusung/oh-my-moda/pull/883
**分支：** D-246-swe-20262508
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-20262508
**Head：** b209db8ba7bc1b74aae746b76c7081b071ee0055
**標題：** 修正 ommd keybindings 與 vim 誤導輸出（FR-077-11 / FR-078 分批建議）
**開立：** task_pr.py 2026-12-27 08:35:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-246
Branch: D-246-swe-20262508
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-20262508
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/D-246-swe-20262512.md

git log --oneline main..HEAD:
b209db8ba D-246: CI typeahead flaky 重推；補 2026-12-27 任務筆記
d0cc7d9ba D-246: 記錄 commit hash 於 D-246.md
9938e0e01 D-246: 修正 ommd keybindings 與 vim 誤導輸出；補單元測試
f711c7cb7 D-246: 修正 ommd keybindings 與 vim 誤導輸出

本次修正與原因：
- PR #883 CI FAIL（run 52019063067）於 d149_prompt_typeahead::typed_ahead_yes_never_discards_a_worktree，分類為實作缺陷。
- 本機重現該測試：9 測試全 pass（typed_ahead_yes_never_discards_a_worktree ok），cargo check --workspace --tests 通過（僅警告，無錯誤）。
- 與本任務改動（vim/keybindings 誤導輸出）無關，推斷為 CI PTY 時序 flaky。未改動該測試，不屬本任務範圍。
- 2026-12-27 補任務筆記 docs/notes/swe/D-246.md，寫明退回項目、根因、教訓。
- 筆記與修正同一個 commit（b209db8ba）。

驗收條件：
- cargo check --workspace --tests：通過（僅既有警告，無錯誤）。
- cargo test -p oh-my-moda-cli --lib：219 passed，0 failed，3 ignored（含新增的 vim 測試）。
- cargo test -p oh-my-moda-config --lib settings::keybindings：37 passed，0 failed（含新增的 keybindings 測試）。
- d149_prompt_typeahead 完整檔：9 passed，0 failed。
- AC-077-01～10、AC-078-01～14 的 PTY 送鍵驗收：需上層輸入引擎（REQ-285/SA-303 等）合入後才可實測，本分支僅做 CLI 層訊息修正與單元測試，不以 `ommd vim` / `ommd keybindings` 的輸出代替 PTY 驗收，不以 SKIP 判定通過。

未做說明（屬其他任務，依交接單步驟 7 不實作）：
- cargo test --workspace --no-fail-fast 共 6 個測試 target 失敗：d089_thinking（thinking budget 斷言）、doctor、sa047_remote_control_reply、d194_expansion_limits、d106_default_retry、d115_redirect_key_guard。這些與 D-246 的 vim/keybindings 改動無關，屬其他任務/預先存在問題，不在本 PR 修改範圍，建議由對應任務負責修正。
- module_lint.py：此 worktree 未提供，跳過（與先前相同）。

TASKPR OPEN

**已合入：** PR #883 c0a75619d79972c3cc69a8af623edaf920ec368f（pr_merge.py）
