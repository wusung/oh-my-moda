**Task ID:** D-428
**PR:** #1169 https://github.com/wusung/oh-my-moda/pull/1169
**分支：** D-428-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-428-swe-20262775
**Head：** 3b290a3b98cc8e7447b184b1abc2098cc8be6b5a
**標題：** 偽造的 .git 檔不能再存取別的專案的記憶
**開立：** task_pr.py 2027-01-01 11:33:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-428
**分支:** D-428-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-428-swe-20262775

本次修正：解決 PR #1169 與 main 的衝突（推進器 classify 為衝突／實作缺陷，D-428-verify-fail.md）。在 worktree 內 `git merge main`（不 rebase／force），以 Edit 工具解決兩處衝突：
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：d420_session_start_long（main）與 d428_forged_gitfile（本分支）依字母序並存；sa415_param_rules（main）與既有 sa 註冊行並存；移除 <<<<<<< / ======= / >>>>>>> 標記。
- docs/usage.md：自動合併，無內容衝突。
筆記同步寫入 docs/notes/swe/D-428.md（## 2027-01-01 swe-20262859：結果／根因／教訓），與修正同一個 commit。

`git log --oneline main..HEAD`：
a97fe12eed Merge branch 'main' into D-428-swe-20262775
fdf9a5bd9f D-428: 解決 PR #1169 與 main 衝突（merge main）
0e66a06878 Merge branch 'TESTLIST-anchors' into D-428-swe-20262775
e434bbca9c Merge branch 'main' into D-428-swe-20262775
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
41742db483 D-428: 記憶的專案改用信任單位判定，偽造的 .git 不再指到別的專案
cb10cf9654 D-428: 偽造 .git 指到別的專案記憶的測試

驗收條件：
- 分支與 main 無衝突，GitHub 能合併（PR #1169 同一張重推，重新 review 新 head）。
- `quick_test.py test oh-my-moda-cli d428_forged_gitfile`：QUICK PASS，4 項通過（run 53075487104）。
