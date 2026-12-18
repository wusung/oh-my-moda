**Task ID:** SA-074
**PR:** #330 https://github.com/wusung/oh-my-moda/pull/330
**分支：** SA-074-swe-20261711
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261711
**Head：** 38ddafae9b05b175f2ffe63903bdeb09fcfb50b4
**標題：** Redo --run 旗標進入持續互動模式（REQ-016）
**開立：** task_pr.py 2026-12-18 20:03:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074
**分支:** SA-074-swe-20261711
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261711
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20261722.md

**main..HEAD:**
```
38ddafae9 SA-074: swe-20261720 已解決所有 verify-fail 退回項目，PR #327 已合入；補寫 swe-20261722 筆記（結果、根因、教訓）
```

**本次修正與原因：**
SA-074-verify-fail.md 列舉之所有退回項目（PR #325 merge-guard FAIL／與 main 衝突、PR #327 review agent FAIL／與 main 衝突）皆已由 swe-20261720 解決並合入 main（PR #327 已合入，見 handoff/SA-074-merge-platform.md 已合入註記）。本次僅補寫 docs/notes/swe/SA-074.md 筆記 `## 2026-12-18 swe-20261722` 節，記錄結果、根因、教訓；不改任何 crates/ 程式碼。

本機驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全工作區 0 失敗。

**驗收條件：**
- AC-016-01：`ommd --run --print "test"` 進入互動模式，輸入 `exit` 後回傳 `test`、exit 0（--run 已於主線實作）。
- AC-016-02：未加 `--run` 時 `ommd --print "test"` 直接執行並退出，exit 0（維持 ✅）。

**純文件：** 是

**已合入：** PR #330 d3efdec3373489e818ac978e358e96b437b0efea（pr_merge.py）
