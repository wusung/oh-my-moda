**Task ID:** D-232
**PR:** #1101 https://github.com/wusung/oh-my-moda/pull/1101
**分支：** D-232-swe-20262779
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-232-swe-20262779
**Head：** ee22d2f0c4f8586ca24160971ab134bd5f9f2583
**標題：** markdown 與 Claude Code 對齊的細節（項目 1～10）
**開立：** task_pr.py 2026-12-31 20:15:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-232
分支: D-232-swe-20262779
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-232-swe-20262779
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-232-swe-20262779.md

git log --oneline main..HEAD:
ee22d2f0c Merge branch 'main' into D-232-swe-20262779
680dce87a D-232: 中斷列測試改用保留空白列的畫面
0a88c5e6f Merge branch 'main' into D-232-swe-20262779
1257e96b0 D-232: Tab 與行首空白的舊期望值改為 Claude Code 的結果
48c15e310 D-232: 中斷列測試改看畫面，補正使用說明
6d9d79b73 D-232: 中斷列空列的端到端測試與文件
0b4cddf80 D-232: markdown 的空白、Tab、連結、清單與折行對齊 Claude Code

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/markdown/block.rs：項目 1（段落保留行首半形空白）、項目 4（引用後的下一個項目不空列）
- oh-my-moda/crates/oh-my-moda-cli/src/markdown/inline.rs：項目 3（連結文字＝網址時只顯示一次）、項目 6（&#+160; 原樣顯示）
- oh-my-moda/crates/oh-my-moda-cli/src/markdown/line.rs：項目 2（Tab 停在 8 倍數，表格與 HTML 也是）
- oh-my-moda/crates/oh-my-moda-cli/src/markdown/number.rs：項目 5（由 0 開始的巢狀編號整個用數字，內外層不受影響）
- oh-my-moda/crates/oh-my-moda-cli/src/markdown/table.rs：項目 8（表格儲存格全形空白不改，現況已與 Claude Code 一致；只補測試）
- oh-my-moda/crates/oh-my-moda-cli/src/markdown/wrap.rs：項目 10（文字只在空白處換列，超過整列寬度才切開）
- oh-my-moda/crates/oh-my-moda-cli/src/markdown/tests/aligned.rs：新增單元測試涵蓋項目 1～10
- oh-my-moda/crates/oh-my-moda-cli/src/dialogue.rs：項目 9（中斷列之後空一列）
- oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs：項目 9（顯示中斷列後空一列）
- oh-my-moda/crates/oh-my-moda-cli/src/interactive/queued.rs：項目 9（同）
- oh-my-moda/crates/oh-my-moda-cli/src/interactive/skill_prompt.rs：項目 9（同）
- oh-my-moda/crates/oh-my-moda-cli/src/interactive/submission.rs：項目 9（同）
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d232_interrupted_gap.rs：端到端測試（項目 9：中斷列之後空一列，再是 ❯ 提示）
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：登記 d232_interrupted_gap
- oh-my-moda/docs/usage.md、docs/usage.md：補第 1、2、3、10 項，標「v0.12.0 起，尚未出版」
- docs/notes/swe/D-232.md：任務筆記（決定、檔案位置、測試）

驗收條件：
- module_lint OK 1619；baseline 未調高（未調高）
- quick_test check oh-my-moda-cli：QUICK PASS local
- 單元測試 aligned（項目 1～10）已加入 markdown/tests/aligned.rs；e2e d232_interrupted_gap 已加入
- Step 5 --lib：先前 2 項舊測試因項目 7 行為改變失敗，已在 commit 1257e96b0 將舊期望值改為 Claude Code 2.1.357 實測結果（lead 判斷）；中斷列 e2e 測試已改用保留空白列的畫面（commit 680dce87a）；其餘 d232_、d213_、d224_、d200_、d217_、d236_、d188_、sa210_ 待 Step 5 後半續跑
TASKPR OPEN
