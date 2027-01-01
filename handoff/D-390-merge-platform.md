**Task ID:** D-390
**PR:** #1138 https://github.com/wusung/oh-my-moda/pull/1138
**分支：** D-390-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-390-swe-20262788
**Head：** 4c4fe67aab7fec24648164ebf248bef4b77c8aec
**標題：** API 錯誤的 result.subtype 改為 success
**開立：** task_pr.py 2027-01-01 12:16:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
本次修正：將 main 合併進分支 D-390-swe-20262788（`git merge main`，不 rebase），解決 PR #1138 與 main 的衝突（worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-390-swe-20262788，新 head 4c4fe67aab）。

退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/D-390-verify-fail.md（原因：PR 與 main 衝突；分類：實作缺陷）。
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-390-swe-20262887.md

與 main 相比的變更（`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-390-swe-20262788 log --oneline main..HEAD`）：
4c4fe67aab D-390: 將 main 合併進分支 D-390-swe-20262788，解 tests/it/main.rs sa369 註冊衝突
8b26ca97c6 D-390: 將 main 合併進分支 D-390-swe-20262788 並解測試模組註冊衝突
45432d614e D-390: 解與 main 的合併衝突（PR #1138 可重新合併）
5054ea8885 Merge branch 'TESTLIST-anchors' into D-390-swe-20262788
aaef9b2575 Merge branch 'main' into D-390-swe-20262788
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
f3f7026e6f Merge branch 'main' into D-390-swe-20262788
7c72d95d9d Merge branch 'main' into D-390-swe-20262788
28c45f4042 D-390: 驗收腳本依部署版 commit 判斷 API 錯誤的 subtype
1bb91b53e0 D-390: API 錯誤的 result.subtype 改為 success（is_error 與結束碼不變）
e39fab1deb D-390: 回應不可用的錯誤改用 ResponseError 型別（行為不變）

行為不變：僅解決與 main 的衝突，D-390 本身無行為改動。

驗收條件：
- `result.subtype` 在模型 API 錯誤時為 `success`、`is_error` 為 `true`，與 Claude Code 相同；結束碼仍為 1。
- 只依錯誤型別判斷，不比對文字。超過 `--max-turns`、結構化輸出重試用盡等情形的 `subtype` 不變。
- 互動模式的錯誤畫面不變。
- 驗收腳本 `D-107.sh`、`D-048.sh` 依部署版 commit 判斷應接受的值。

測試：
- oh-my-moda-cli `d390_`：7 項通過（GitHub QUICK PASS，run 53086654260）
