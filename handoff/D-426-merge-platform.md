**Task ID:** D-426
**PR:** #1173 https://github.com/wusung/oh-my-moda/pull/1173
**分支：** D-426-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792
**Head：** 2f1bbe3e05420fa3187fa34027af5a888ac0593f
**標題：** D-426: 將目前 main 合入分支，解決 PR #1173 與 main 衝突
**開立：** task_pr.py 2027-01-01 10:35:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-426
**分支:** D-426-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-426-swe-20262863.md

`git merge main`（不 rebase／force）已在 worktree 內兩次執行，合併目前 main；唯一內容衝突 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 已以 Edit 工具解決，依字母序保留 main 的 `mod d378_plans_dir_scope;`、`mod d420_session_start_long;` 與 D-426 的 `mod d426_sandbox_state_dirs;`；筆記 `docs/notes/swe/D-426.md` 尾追加 `## 2027-01-01 swe-20262863` 修正筆記（結果／根因／教訓，引用 handoff/D-426-verify-fail.md），與合併同一 commit；再次 `git merge main` 合併目前 main（HEAD 第二父即目前 main `ea13aeff6f`）。

`git log --oneline main..HEAD`：
2f1bbe3e05 Merge branch 'main' into D-426-swe-20262792
470b079d8c D-426: 將目前 main 合入分支，解決 PR #1173 與 main 衝突，並補寫修正筆記
d5cc132071 Merge branch 'main' into D-426-swe-20262792
a77269cc57 D-426: 將 main 併入分支，解決 PR #1173 測試模組註冊衝突
a008627cb3 D-426: 記錄 PR #1173 與 main 衝突的修正筆記
9720d06b7b D-426: 狀態目錄的佔位改為目錄
cab11a08c9 D-426: 沙箱把兩個狀態目錄佔位成 JSON 檔的重現測試

驗收條件：
- 分支可與目前 main 乾淨合併（`git merge main` 無殘留衝突，`main` 為合併提交第二父提交）。
- `quick_test.py test oh-my-moda-cli d426_`：QUICK PASS（1 passed），https://github.com/wusung/oh-my-moda/actions/runs/53076374572。
