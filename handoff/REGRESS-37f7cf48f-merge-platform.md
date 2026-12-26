**Task ID:** REGRESS-37f7cf48f
**PR:** #806 https://github.com/wusung/oh-my-moda/pull/806
**分支：** REGRESS-37f7cf48f-rel-swe-20262407
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262407
**Head：** e21f36f21f841474a56a5c5ade2e190add6bb03b
**標題：** [REGRESS-37f7cf48f-rel-swe-20262407] auto 模式捨棄 worktree 變更一律詢問使用者
**開立：** task_pr.py 2026-12-26 03:28:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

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

## 第二次退回（核准後仍不移除）的處理

問題成立：`auto` 互動模式下，使用者核准沒有 `discard_changes` 的 `remove` 之後，工具仍以「有變更」拒絕，worktree 沒有移除。

- `Tool::auto_ask` 改為回傳會失去的內容（`Loss`）；使用者核准後，把核准的內容交給 `ExitWorktreeTool`。
- 移除前仍重新計算，內容與核准時不同就不移除。沒有核准也沒有 `discard_changes` 時照舊拒絕。
- 新增 `d249_auto_asks_user.rs`（5 項，AC-189-33）：核准、拒絕、核准後內容改變，並確認沒有送分類器。
- 不需要核准的動作（沒有變更的 `remove`、`keep`、以 `name` 建立、庫內 `path`）在 `auto` 模式直接執行，不送分類器（AC-189-33 末項）；原本會送，分類器沒有結果時還會詢問。其他工具的判定順序屬 D-133，未改。

**已合入：** PR #806 a036d9e78643529918fc4fc9a5733344974c7d90（pr_merge.py）
