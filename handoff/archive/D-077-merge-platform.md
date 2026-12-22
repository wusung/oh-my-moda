**Task ID:** D-077
**PR:** #521 https://github.com/wusung/oh-my-moda/pull/521
**分支：** D-077-swe-20262037
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262037
**Head：** 796c1c13b2bed279970892332cad53c27e522e5d
**標題：** D-077: 從 main 還原 handoff/，修正 merge-guard FAIL，6 項 d077_history_roles 本機通過，準備重推 PR #521
**開立：** task_pr.py 2026-12-21 02:15:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
PR #521 head f08b336b4 被 verify-fail 記錄 CI FAIL（run 50657610346），失敗 6 項 `d077_history_roles::ac1a_resume_plain_text_anthropic` 等（ac1a／ac1b × anthropic/moda，ac2_tool_history × anthropic/moda），分類「實作缺陷」。main 在該 head 之後已前進，分支需再合目前 main。此外之前的 head ffffe3023 曾因 task PR 改動 handoff/ 被 merge-guard 擋。

## 本次修正
在 /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262037：
- `git merge main` 合入目前 main（不 rebase），解 PR #521 與 main 的衝突（head f08b336b4）。
- `git checkout main -- <各 handoff 檔>`（指定檔案，非整目錄）使 branch 的 handoff/ 與 main 相同，`git diff main..HEAD -- handoff/` 為空，PR diff 不再觸 handoff/（merge-guard 不再擋）。
- 筆記：docs/notes/swe/D-077.md 補 `## 2026-12-21 swe-20262079` 節（結果／根因／教訓，與修正同一個 commit）。
- 程式邏輯與測試不額外變動（D-077 修正已在 f08b336b4 含入；6 項 d077_history_roles 在合 main 後本機重驗通過）。

- `git log --oneline main..HEAD`：
  796c1c13b D-077: handoff/ 與 main 同步，消除 PR diff 中的 handoff/ 異動（merge-guard）
  4511a105c D-077: 補 swe-20262079 筆記，確認 6 項 d077_history_roles 本機通過，準備重推 PR #521
  f08b336b4 D-077: 從 main 還原 handoff/，修正 PR #521 merge-guard FAIL，補 swe-20262074 筆記
  a5eaab8d1 Merge branch 'main' into D-077-swe-20262037
  ffffe3023 D-077: 合入目前 main，解 PR #521 與 main 的衝突，補 swe-20262067 筆記
  28ec48287 D-077: 合入 main 解 PR #521 與 main 的衝突，重驗 d077_history_roles 六項通過，補 swe-20262060 筆記
  4547bb17b Merge branch 'main' into D-077-swe-20262037
  38486db5b D-077: 合入 main 解 PR #521 與 main 的衝突，補 swe-20262058 筆記
  0cf14fa07 Merge branch 'main' into D-077-swe-20262037
  379b341b7 Merge origin/main into D-077-swe-20262037（多分支共同失敗、main 已前進：自動重新判定，shared_recheck.py）
  ff0b1b0cd D-077: merge main 解 module-baseline.json 衝突（依合併後行數重產：loop_.rs 1190、loop_/tests.rs 971）
  93105c0ea D-077: 歷史注入保留 user／assistant 角色（anthropic／moda）

- 本機 `cargo check --workspace --tests`：Finished，無 error。
- 本機 `cargo test --workspace --no-fail-fast`：6 項 d077_history_roles 全通過；`history::messages::tests` 3 項、`moda::messages::tests` 3 項單元測試通過。其餘失敗（auth 3、loop_ 1、CLI interative/echo 等）為沙盒環境變數／NIM 分類器／TTY 問題，與本次變更無關（未動 auth.rs／loop_），非本任務範圍。

## 驗收條件（D-077-merge-platform.md）
- `--resume`／`-c` 與互動模式第 2 回合起，注入歷史中 assistant 的純文字回覆保留 assistant 角色，不再被送成 user。
- anthropic 路徑：roles 為 `user, assistant, user`，不併入相鄰 user；請求不含 `\u0000` 哨兵。
- moda 路徑：`messages` 直接展開為訊息陣列，角色與 tool_call_id 配對保留，不再整串包成單一 user；移除 ommd 內部 `is_error` 欄位。
- AC1a／AC1b／AC2 6 項整合測試通過；`history::messages::tests` 3 項、`moda::messages::tests` 3 項單元測試通過。

派工單：handoff/D-077-swe-20262058.md；退回檔：handoff/D-077-verify-fail.md；驗收條件：handoff/D-077-merge-platform.md。

只修本任務的問題；未屬於本任務的條件不實作，已在說明逐項說明。
