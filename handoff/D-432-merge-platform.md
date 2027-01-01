**Task ID:** D-432
**PR:** #1170 https://github.com/wusung/oh-my-moda/pull/1170
**分支：** D-432-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-432-swe-20262775
**Head：** cbadaf03916e0af153256942f6b73fc6d8d398df
**標題：** 沒有遠端時從目前 HEAD 建立 worktree
**開立：** task_pr.py 2027-01-01 18:48:51（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-432
**分支:** D-432-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-432-swe-20262775
**派工單:** handoff/D-432-swe-20262958.md
**失敗參考:** handoff/D-432-verify-fail.md（CI FAIL run 53025651686 job=lint；PR #1170 與 main 衝突，多度退回）
**驗收參考:** handoff/D-432-merge-platform.md

本次修正：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-432-swe-20262775 內執行 `git merge main`（不 rebase／force）解決 PR #1170 與 main 的衝突；衝突集中於 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的 `mod sa415_param_rules;` 重複宣告，採 main 側單一登記並置於字母順序正確位置（sa403 之後、safe_mode 之前），避免重複模組宣告；補 `docs/notes/swe/D-432.md` 2027-01-01 swe-20262958 修正筆記（結果／根因／教訓）。再次執行 `git merge main` 納入最新 main（HEAD 前進至 cbadaf0391，main 已為 HEAD 祖先）。只修本任務問題（分類：實作缺陷：lint FAIL 與 main 衝突），未動其他任務範圍。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-432-swe-20262775 log --oneline main..HEAD`：
cbadaf0391 Merge branch 'main' into D-432-swe-20262775
8280867a47 D-432: 合併 main 解決 PR #1170 與 main 衝突；tests/it/main.rs sa415 模組宣告採 main 側單一登記；補 swe-20262958 修正筆記
d17a1ee7a8 D-432: 合併 main 解決 PR #1170 與 main 衝突；補修正筆記
1796fa4d07 Merge branch 'main' into D-432-swe-20262775
11e130db05 D-432: 加入 2027-01-01 swe-20262861 修正筆記（CI lint FAIL 與 main 衝突根因與教訓）
019f4d05c5 D-432: 合併 main 解決 PR #1170 與 main 的衝突（tests/it/main.rs mod 宣告）
574a61c67e Merge branch 'TESTLIST-anchors' into D-432-swe-20262775
553d6c0544 Merge branch 'main' into D-432-swe-20262775
eaf3cfcee9 D-432: d152 的 fresh 案例改以遠端主分支為基準
6c181843f5 D-432: worktree.baseRef 的 fresh 沒有遠端時以目前 HEAD 為基礎
52eab66558 D-432: 沒有遠端時 fresh 應從 HEAD 建 worktree 的測試

驗證：
- scripts/py/module_lint.py：MODULE-LINT OK 1686（無新違規）
- quick_test.py check oh-my-moda-cli：QUICK PASS local 8280867a4（前述；此次 merge 僅動 handoff/ 文件，未碰 Rust 原始碼）
- quick_test.py test oh-my-moda-cli d432_：1 項通過（run 53127158011，QUICK PASS）

驗收條件：分支已包含最新 main（main 為 HEAD 祖先），PR #1170 與 main 不再衝突，可合併。
