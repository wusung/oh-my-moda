**Task ID:** D-077
**PR:** #521 https://github.com/wusung/oh-my-moda/pull/521
**分支：** D-077-swe-20262037
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262037
**Head：** 38486db5beb059a31885e9ee8e562acfb012b515
**標題：** D-077: 歷史注入保留 user／assistant 角色
**開立：** task_pr.py 2026-12-20 23:36:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
PR #521 與 main 衝突（GitHub 無法合併），且 CI run 50641485443 的 6 項 d077_history_roles 在舊 head 上失敗（D-077-verify-fail.md）。分類：實作缺陷。只修本任務的問題。

## 本次修正
在 /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262037 執行 `git merge main`（不 rebase）解衝突，並補交接筆記。D-077 的程式邏輯（history/messages.rs、moda/messages.rs、loop_.rs plain_role、ASSISTANT_TEXT_PREFIX 哨兵）與測試維持不變，本輪不額外改程式。

- `git log --oneline main..HEAD`：
  38486db5b D-077: 合入 main 解 PR #521 與 main 的衝突，補 swe-20262058 筆記
  0cf14fa07 Merge branch 'main' into D-077-swe-20262037
  379b341b7 Merge origin/main into D-077-swe-20262037（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
  ff0b1b0cd D-077: merge main 解 module-baseline.json 衝突（依合併後行數重產：loop_.rs 1190、loop_/tests.rs 971）
  93105c0ea D-077: 歷史注入保留 user／assistant 角色（anthropic／moda）

- 本機 `cargo check --workspace --tests`：Finished，無 error。
- 本機 `cargo test --workspace --no-fail-fast`：全部 6 項 d077_history_roles 通過（ac1a／ac1b × anthropic/moda，ac2_tool_history × anthropic/moda）。其餘失敗目標（auth_status、d018_input_echo、sa074_run_loop、loop_::tests::test_permission_checking）與 main 的同一檔案完全相同（git diff main 為空），屬需真模型／TTY 的既有環境問題，不屬本任務；與此前 `git archive` base 原始碼重跑失敗相同。
- `scripts/py/module_lint.py`：MODULE-LINT OK 475。
- 筆記：docs/notes/swe/D-077.md 補 `## 2026-12-20 swe-20262058` 節（結果／根因／教訓）。

## 驗收條件（D-077-merge-platform.md）
- `--resume`／`-c` 與互動模式第 2 回合起，注入歷史中 assistant 的純文字回覆保留 assistant 角色，不再被送成 user。
- anthropic 路徑：roles 為 `user, assistant, user`，不併入相鄰 user；請求不含 `\u0000` 哨兵。
- moda 路徑：`messages` 直接展開為訊息陣列，角色與 tool_call_id 配對保留，不再整串包成單一 user；移除 ommd 內部 `is_error` 欄位。
- AC1a／AC1b／AC2 6 項整合測試通過；`history::messages::tests` 3 項、`moda::messages::tests` 3 項單元測試通過。

派工單：handoff/D-077-swe-20262058.md；退回檔：handoff/D-077-verify-fail.md；驗收條件：handoff/D-077-merge-platform.md。
