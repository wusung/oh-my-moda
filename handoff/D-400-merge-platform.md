**Task ID:** D-400
**PR:** #1151 https://github.com/wusung/oh-my-moda/pull/1151
**分支：** D-400-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-400-swe-20262792
**Head：** b6b0ae60c6f48bf9c7edbf4cf60969704f20500b
**標題：** 網頁擷取的核准選單顯示實際主機
**開立：** task_pr.py 2027-01-01 11:16:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-400
**分支:** D-400-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-400-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-400-swe-20262851.md

本次修正（重推同一張 PR #1151，不合併、不移除 worktree）：

退回原因：與 main 衝突（handoff/D-400-verify-fail.md：「分支 D-400-swe-20262792 的 PR #1151 與 main 衝突，GitHub 無法合併」），以及 CI NEWFAIL sa376_mtls::endpoint_refuses_without_a_client_certificate run=53071227170。

修正：
1. 在 worktree 內 `git merge main`（不 rebase），自動合併無衝突，HEAD c4769d6819；本分支保留 D-400 本身改動（dialog/approval_prompt/d400_fetch_host 與 docs/usage.md），tool/bash.rs、classifier.rs 已與 main 一致，sa376_mtls 相關程式碼與 main 相同。
2. 附 docs/notes/swe/D-400.md 筆記，記錄 2027-01-01 swe-20262877 輪結果、根因與教訓。
一併 commit（合併 commit c4769d6819 + 筆記 commit b6b0ae60c6）。

`git log --oneline main..HEAD`：
c4769d6819 Merge branch 'main' into D-400-swe-20262792
b6b0ae60c6 D-400: 合併 main 解決 PR #1151 與 main 衝突，附 2027-01-01 swe-20262877 筆記
44cc3ec7c0 D-400: webfetch 核准選單顯示實際主機
18f501a061 D-400: 端到端測試改用只在選單內的字串定位

驗收條件（參考 handoff/D-400-merge-platform.md）：
- webfetch 核准選單標題下一列顯示 `the model wants to fetch content from <主機>`；主機由 reqwest::Url 與送出請求相同的解析器取得（`https://trusted.example@evil.example/` 顯示 `evil.example`）；不含帳號密碼與埠號；網址無法解析時寫 `(invalid URL)`。
- 主機過長時折行、不省略；內容超過畫面高度時，在原因列之前再顯示一次主機行。
- 文字詢問（沒有固定底部區）的摘要仍是 `Fetch from <主機>`，未改。

驗證：quick_test oh-my-moda-cli d400_fetch_host → QUICK PASS，2 項通過（run 53080681446）。
