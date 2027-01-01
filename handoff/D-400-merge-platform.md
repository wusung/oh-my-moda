**Task ID:** D-400
**PR:** #1151 https://github.com/wusung/oh-my-moda/pull/1151
**分支：** D-400-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-400-swe-20262792
**Head：** 0e1b6b1fa24674f97da4483a8c6f9e576fd2bbbc
**標題：** 網頁擷取的核准選單顯示實際主機
**開立：** task_pr.py 2027-01-01 06:12:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-400
**分支:** D-400-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-400-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-400-swe-20262810.md

本次修正（重推同一張 PR #1151，不合併、不移除 worktree）：
退回原因：與 main 衝突（handoff/D-400-verify-fail.md：「分支 D-400-swe-20262792 的 PR #1151 與 main 衝突，GitHub 無法合併」）。
修正：在 worktree 內 `git merge main`（不 rebase），解衝突後 commit，再重推。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：字母序 mod 清單衝突（main 新增 `mod d378_plans_dir_scope;`，本分支新增 `mod d400_fetch_host;`），保留兩者並依字母序並存（d378 < d400）。
- `docs/usage.md`：自動合併，D-400 的 webfetch 說明列保留。
- `docs/notes/swe/D-400.md`：補 `## 2027-01-01 swe-20262810` 筆記（結果、根因、教訓）。
其餘為 main 自分支推開後的內容，已併入本分支，使 PR 與 main 可合併。

`git log --oneline main..HEAD`：
0e1b6b1fa2 D-400: 合併 main 解決 PR #1151 與 main 的衝突
2c0cc23b96 Merge branch 'main' into D-400-swe-20262792
18f501a061 D-400: 端到端測試改用只在選單內的字串定位
44cc3ec7c0 D-400: webfetch 核准選單顯示實際主機

驗收條件（參考 handoff/D-400-merge-platform.md）：
- webfetch 核准選單標題下一列顯示 `the model wants to fetch content from <主機>`；主機由 reqwest::Url 與送出請求相同的解析器取得（`https://trusted.example@evil.example/` 顯示 `evil.example`）；不含帳號密碼與埠號；網址無法解析時寫 `(invalid URL)`。
- 主機過長時折行、不省略；內容超過畫面高度時，在原因列之前再顯示一次主機行。
- 文字詢問（沒有固定底部區）的摘要仍是 `Fetch from <主機>`，未改。

驗證：quick_test oh-my-moda-cli d400_fetch_host → QUICK PASS，2 項通過（https://github.com/wusung/oh-my-moda/actions/runs/53045818868）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
