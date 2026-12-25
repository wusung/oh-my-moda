**Task ID:** REGRESS-37f7cf48f
**PR:** #806 https://github.com/wusung/oh-my-moda/pull/806
**分支：** REGRESS-37f7cf48f-rel-swe-20262407
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262407
**Head：** 0d17a7af12e7e73d4b7ef2e0b5650818eff8d5ed
**標題：** auto 模式捨棄 worktree 變更一律詢問使用者
**開立：** task_pr.py 2026-12-26 01:42:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** REGRESS-37f7cf48f
**分支：** REGRESS-37f7cf48f-rel-swe-20262407
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262407

`auto` 模式下，以 `path` 進入 `.claude/worktrees/` 外（7e）與移除有變更的 worktree（7f）一律由本機使用者核准，不交給分類器；`-p` 沒有人能回答，因此拒絕。依據：REQ-189 FR-189-13 `auto` 欄、AC-189-33（PM 裁決 Q3，2026-12-24）。

## 改動

- `Tool::auto_ask`：工具宣告在 `auto` 模式下必須由使用者核准的說明；`EnterWorktreeTool`（7e）與 `ExitWorktreeTool`（7f）實作。
- `ToolPermission::AutoAsk`：不送分類器。deny 規則與 PreToolUse hook 的詢問仍先於此判定。
- `loop_/tool_permission/tests.rs`：三項單元測試（`auto` 會詢問、其他模式不受影響、沒有宣告的工具照舊送分類器）。

## 上次退回（CI 新失敗 2 項）的處理

`d249_exit_modes` 的兩項寫於裁決之前（D-249），期望 `auto` 由分類器決定，與 FR-189-13 現行條文相反。條文寫明「不以分類器結果放行或拒絕」「`-p` 視為拒絕」，因此修改的是測試：

- `auto_keeps_changes_whatever_the_classifier_says`（原 `auto_keeps_changes_unless_the_review_allows`）：分類器允許、拒絕、無結果三種都必須保留變更，且回報需要核准。比原測試多驗「允許也不放行」。
- `the_same_call_discards_when_approved`：對照組只留 `bypassPermissions`。

互動模式的 `auto` 詢問由 `d249_exit_approval::l1_plan_and_auto_ask_before_discarding` 涵蓋，未修改。
