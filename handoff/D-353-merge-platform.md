**Task ID:** D-353
**PR:** #1187 https://github.com/wusung/oh-my-moda/pull/1187
**分支：** D-353-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-353-swe-20262792
**Head：** 70be9a09267155f13d50f449540b56adb6329bb3
**標題：** D-353、D-345：修正與 main 的合併衝突（stop hook stderr 只印一次、--bare 套用所選代理提示）
**開立：** task_pr.py 2027-01-01 11:23:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-353
**分支:** D-353-swe-20262792
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-353-swe-20262792
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-353-swe-20262878.md

**本次修正與原因：** PR #1187 CI lint FAIL（run 53071861492，job=lint；D-353-verify-fail.md：「CI FAIL 53071861492 job=lint」）。module_lint 對頭分支回報 2 違規：oh-my-moda/crates/oh-my-moda-cli/tests/it/d420_session_start_long.rs 與 sa415_param_rules.rs 檔案存在，卻未在 tests/it/main.rs 登記 mod 宣告，CI lint 擋下與 main 合併。依字母序在 // d420 與 // sa415 註解後補上 `mod d420_session_start_long;`、`mod sa415_param_rules;`；補交修正筆記 docs/notes/swe/D-353.md `## 2027-01-01 swe-20262878` 節（結果／根因／教訓）。未改動 D-353／D-345 行為。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-353-swe-20262792 log --oneline main..HEAD`:

70be9a0926 D-353: 登記 tests/it 未註冊的 mod，清除 CI lint FAIL（d420_session_start_long、sa415_param_rules）
f8d45e0b0f Merge branch 'main' into D-353-swe-20262792
d8b7652305 D-353: 合入 main，解決 PR #1187 與 main 的合併衝突
b663d6ddb2 D-353: 記錄 PR #1187 與 main 合併衝突的修正筆記
34815ef724 Merge branch 'TESTLIST-anchors' into D-353-swe-20262792
6cfa5a0bb1 Merge branch 'main' into D-353-swe-20262792
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
78e92170c3 D-345: --bare 下套用 --agent 的系統提示
dc2298c94d D-353: Stop hook 警告的 stderr 只印一次

**驗收條件：**
- PR #1187 與 main 能合併（merge-guard、CI、review 皆通過；合併由推進器以 pr-merge.sh 執行，本任務不自行合併）。
- 本機 `cargo check --tests` oh-my-moda-cli：QUICK PASS local（head 70be9a092）。
- GitHub quick-test：`d353_stop_warning_once` 1 項通過（run 53080510961），`d345_bare_agent` 2 項通過（run 53080758089），`d420_session_start_long` 3 項通過（run 53081076694），`sa415_param_rules` 13 項通過（run 53081314995）。
- `module_lint`：MODULE-LINT OK 1678。

不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會開 review tab 與合併判定。
