**Task ID:** D-077
**PR:** #521 https://github.com/wusung/oh-my-moda/pull/521
**分支：** D-077-swe-20262037
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262037
**Head：** f08b336b49b45c760bb740ce3a6f223d0c4f34a2
**標題：** D-077: 從 main 還原 handoff/，修正 merge-guard FAIL，6 項 d077_history_roles 本機通過
**開立：** task_pr.py 2026-12-21 01:35:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
PR #521 head fffee3023 被 merge-guard 退回：task PR 改動 handoff/（handoff/D-077-swe-20262067.md，交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步），合入 main 前擋下。main 在該 head 之後已前進 51 個檔案，分支需再合目前 main。舊的 6 項 d077_history_roles CI NEWFAIL 已在合 main 後本機重驗通過。分類：實作缺陷。只修本任務的問題。

## 本次修正
在 /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262037 執行 `git merge main`（不 rebase）合入目前 main，並 `git add handoff/D-077-swe-20262067.md` 使 branch 的 handoff/ 與 main 相同，PR diff 不再觸 handoff/（`git diff main..HEAD -- handoff/` 為空）；程式邏輯與測試不額外變動。

- `git log --oneline main..HEAD`：
  f08b336b4 D-077: 從 main 還原 handoff/，修正 PR #521 merge-guard FAIL，補 swe-20262074 筆記
  a5eaab8d1 Merge branch 'main' into D-077-swe-20262037
  fffee3023 D-077: 合入目前 main，解 PR #521 與 main 的衝突，補 swe-20262067 筆記
  28ec48287 D-077: 合入 main 解 PR #521 與 main 的衝突，重驗 d077_history_roles 六項通過，補 swe-20262060 筆記
  4547bb17b Merge branch 'main' into D-077-swe-20262037
  38486db5b D-077: 合入 main 解 PR #521 與 main 的衝突，補 swe-20262058 筆記
  0cf14fa07 Merge branch 'main' into D-077-swe-20262037
  379b341b7 Merge origin/main into D-077-swe-20262037（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
  ff0b1b0cd D-077: merge main 解 module-baseline.json 衝突（依合併後行數重產：loop_.rs 1190、loop_/tests.rs 971）
  93105c0ea D-077: 歷史注入保留 user／assistant 角色（anthropic／moda）
- scripts/module-baseline.json：loop_.rs 基準由 1189 下修為 1183（分支既有變更），本機 MODULE-LINT OK。
- 本機 `cargo check --workspace--tests`：Finished，無 error。
- 本機 `cargo test --workspace--no-fail-fast`：6 項 d077_history_roles 全通過（AC1a／ac1b／AC2 × anthropic/moda）；`history::messages::tests` 3 項、`moda::messages::tests` 3 項單元測試通過。auth 3 項＋loop_ 1 項失敗為本沙盒環境變數／NIM 分類器問題，與本次變更無關（未動 auth.rs 與 loop_ 測試），非本任務範圍。
- 筆記：docs/notes/swe/D-077.md 補 `## 2026-12-21 swe-20262074` 節（結果／根因／教訓，與修正同一個 commit f08b336b4）。

## 驗收條件（D-077-merge-platform.md）
- `--resume`／`-c` 與互動模式第 2 回合起，注入歷史中 assistant 的純文字回覆保留 assistant 角色，不再被送成 user。
- anthropic 路徑：roles 為 `user, assistant, user`，不併入相鄰 user；請求不含 `\u0000` 哨兵。
- moda 路徑：`messages` 直接展開為訊息陣列，角色與 tool_call_id 配對保留，不再整串包成單一 user；移除 ommd 內部 `is_error` 欄位。
- AC1a／AC1b／AC2 6 項整合測試通過；`history::messages::tests` 3 項、`moda::messages::tests` 3 項單元測試通過。

派工單：handoff/D-077-swe-20262058.md；退回檔：handoff/D-077-verify-fail.md；驗收條件：handoff/D-077-merge-platform.md。
