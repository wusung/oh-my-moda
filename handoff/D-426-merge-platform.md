**Task ID:** D-426
**PR:** #1173 https://github.com/wusung/oh-my-moda/pull/1173
**分支：** D-426-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792
**Head：** d5cc13207127557d5e0e3a160ef80d4d36aca94b
**標題：** 沙箱執行期間狀態目錄以目錄佔位
**開立：** task_pr.py 2027-01-01 07:07:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-426
**分支:** D-426-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-426-swe-20262792

PR #1173 與 main 衝突（head 9720d06b7），GitHub 無法合併，退回原因為「衝突」（實作缺陷），參考 handoff/D-426-verify-fail.md。main 隨後又前進至 8e56b3536e，故分支頭再次過時，需重新合併目前 main。

本次修正：在 worktree 內先後兩次 `git merge main`（不 rebase／force）解決衝突（僅 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 有內容衝突，已保留 main 的 `mod d378_plans_dir_scope;` 與 D-426 的 `mod d426_sandbox_state_dirs;`），並補寫 `docs/notes/swe/D-426.md` 修正筆記；筆記與合併同一 commit。

`git log --oneline main..HEAD`：
d5cc132071 Merge branch 'main' into D-426-swe-20262792
a77269cc57 D-426: 將 main 併入分支，解決 PR #1173 測試模組註冊衝突
a008627cb3 D-426: 記錄 PR #1173 與 main 衝突的修正筆記
9720d06b7b D-426: 狀態目錄的佔位改為目錄
cab11a08c9 D-426: 沙箱把兩個狀態目錄佔位成 JSON 檔的重現測試

驗收條件：
- 分支可與目前 main 乾淨合併（`git merge main` 無殘留衝突，`main` 為合併提交第二父提交）。
- `quick_test.py test oh-my-moda-cli d426_`：QUICK PASS（1 passed），https://github.com/wusung/oh-my-moda/actions/runs/53052733051。
