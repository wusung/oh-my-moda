**Task ID:** D-390
**PR:** #1138 https://github.com/wusung/oh-my-moda/pull/1138
**分支：** D-390-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-390-swe-20262788
**Head：** 8b26ca97c6a99bee796b7ff20f97db7a1efd62ef
**標題：** API 錯誤的 result.subtype 改為 success
**開立：** task_pr.py 2027-01-01 09:28:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
本次修正：將 main 合併進分支 D-390-swe-20262788（`git merge main`，不 rebase），自動合併無衝突，已 commit 與筆記一起，解決 PR #1138 與 main 的衝突。

退回檔：/home/ubuntu/Workspace/oh-my-moda/handoff/D-390-verify-fail.md（原因：PR 與 main 衝突；分類：實作缺陷）。
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-390-swe-20262808.md

改了哪些檔（與 main 相比）：
- docs/notes/swe/D-390.md：補 2027-01-01 swe-20262808 筆記（退回項目、根因、教訓）。
- oh-my-moda/crates/oh-my-moda-agent/src/api_error/result_kind.rs：`is_api_error` 只用 `downcast_ref` 判斷 API 錯誤，不比對文字。
- oh-my-moda/crates/oh-my-moda-agent/src/api_error/result_kind/tests.rs：result_kind 單元測試。
- oh-my-moda/crates/oh-my-moda-agent/src/api_error.rs、loop_/empty_response.rs、commands/default/print_failure.rs：空回應、回應不可用改用 ResponseError；print_failure 先判 API 錯誤再判 `maximum iterations`。
- oh-my-moda/crates/oh-my-moda-model/src/error.rs、client_timeouts.rs：ResponseError 型別與超時錯誤。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/d390_result_subtype.rs：新增 D-390 整合測試（subtype 改為 success、is_error 為 true、結束碼仍為 1；只依錯誤型別判斷不比對文字；--max-turns 與結構化輸出重試用盡的 subtype 不變）。
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：註冊 d390_result_subtype 模組。
- oh-my-moda/tests/acceptance/D-048.sh、D-107.sh：驗收腳本依部署版 commit 判斷應接受的 subtype 值。

行為不變：僅解決與 main 的衝突，D-390 本身無行為改動。

測試：
- oh-my-moda-cli `d390_`：7 項通過（GitHub QUICK PASS，run 53042982893）

驗收條件：
- `result.subtype` 在模型 API 錯誤時為 `success`、`is_error` 為 `true`，與 Claude Code 相同；結束碼仍為 1。
- 只依錯誤型別判斷，不比對文字。超過 `--max-turns`、結構化輸出重試用盡等情形的 `subtype` 不變。
- 互動模式的錯誤畫面不變。
- 驗收腳本 `D-107.sh`、`D-048.sh` 依部署版 commit 判斷應接受的值。
