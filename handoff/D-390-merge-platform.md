**Task ID:** D-390
**PR:** #1138 https://github.com/wusung/oh-my-moda/pull/1138
**分支：** D-390-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-390-swe-20262788
**Head：** 9ede8d0e76deeeb0892984ac57f7e9ea4e55a27b
**標題：** D-390: 將 main 合入分支，解 PR #1138 與 main 的合併衝突（tests/it/main.rs 模組註冊）
**開立：** task_pr.py 2027-01-01 19:15:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-390
**分支：** D-390-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-390-swe-20262788
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-390-swe-20262965.md
**退回檔：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-390-verify-fail.md（原因：PR #1138 與 main 衝突；分類：實作缺陷）

## 本次修正與原因
將 main（bdbd0aa76c）合入分支 D-390-swe-20262788（`git merge main`，不 rebase），解決 PR #1138 與 main 的合併衝突。衝突位於 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的 d420、sa369、sa415 三處模組註冊（主分支與 main 平行新增的 `mod` 與 placeholder 註解重疊），以 Edit 工具逐一解決：保留本分支與 main 端的 `mod` 註冊，保留 main 端新增的 placeholder 註解，移除衝突標記。

D-390 本身無行為改動；此次僅解決與 main 的衝突，使 PR #1138 能重新合併。

## 與 main 相比的變更（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-390-swe-20262788 log --oneline main..HEAD`）
9ede8d0e76 D-390: 將 main 合入分支 D-390-swe-20262788，解 oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs 與 main 的模組註冊衝突
979c33dfd9 Merge branch 'main' into D-390-swe-20262788
be460a4777 Merge branch 'main' into D-390-swe-20262788
9d0be897b9 D-390: 將 main 合併進分支 D-390-swe-20262788，解 tests/it/main.rs sa384 註冊衝突
4c4fe67aab D-390: 將 main 合併進分支 D-390-swe-20262788，解 tests/it/main.rs sa369 註冊衝突
8b26ca97c6 D-390: 將 main 合併進分支 D-390-swe-20262788 並解測試模組註冊衝突
45432d614e D-390: 解與 main 的合併衝突（PR #1138 可重新合併）
5054ea8885 Merge branch 'TESTLIST-anchors' into D-390-swe-20262788
aaef9b2575 Merge branch 'main' into D-390-swe-20262788
f3f7026e6f Merge branch 'main' into D-390-swe-20262788
7c72d95d9d Merge branch 'main' into D-390-swe-20262788
28c45f4042 D-390: 驗收腳本依部署版 commit 判斷 API 錯誤的 subtype
1bb91b53e0 D-390: API 錯誤的 result.subtype 改為 success（is_error 與結束碼不變）
e39fab1deb D-390: 回應不可用的錯誤改用 ResponseError 型別（行為不變）

## 驗收條件
- `result.subtype` 在模型 API 錯誤時為 `success`、`is_error` 為 `true`，與 Claude Code 相同；結束碼仍為 1。
- 只依錯誤型別判斷，不比對文字。超過 `--max-turns`、結構化輸出重試用盡等情形的 `subtype` 不變。
- 互動模式的錯誤畫面不變。
- 驗收腳本 `D-107.sh`、`D-048.sh` 依部署版 commit 判斷應接受的值。

## 測試
- oh-my-moda-cli `d390_`：7 項通過（GitHub QUICK PASS，run 53130334337）

與 main 相比的變更僅為解決合併衝突，D-390 本身無行為改動。

**已合入：** PR #1138 26f309fe043a94a03e98aa54ec276e230b99d7b8（pr_merge.py）
