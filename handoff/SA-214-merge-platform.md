**Task ID:** SA-214
**PR:** #172 https://github.com/wusung/oh-my-moda/pull/172
**分支：** SA-214-swe-20261422
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215
**Head：** ca8a17d31932e2507aac49b79a7dd5d9c3d8da85
**標題：** coordinator: commit SA-214 qa materials + SA-175 audit + backlog Deployed updates (SA-197, SA-214)
**開立：** task_pr.py 2026-12-15 14:05:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214 (綜合處理多個半成品)
分支: SA-214-swe-20261422
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/coordinator-cleanup-20261215/oh-my-moda

本 PR 將主 tree 中 4 個超過 30 分鐘未處理的未追蹤／未提交檔案，以及 QA 抽審檔，統一 commit 並開 PR：

1. oh-my-moda/docs/requirements/backlog.md（modified）
   - SA-197 Pending→Deployed（PR #114 head 2604abfb 已合入 main，swe-20261411 cargo check/test 均通過，收尾完成）
   - SA-214 Pending→Deployed（同上，PR #114 已合入）
2. oh-my-moda/docs/acceptance/SA-214.md（new）：qa SA-214 驗收實測（deployed 0.6.0-rc.2 無 scratchpad 實作，FAIL，待 PM 判定）
3. oh-my-moda/tests/acceptance/SA-214.sh（new）：qa SA-214 驗收腳本（AC-197-01/02/03/06/07/08/09/11 FAIL，04/05/10 SKIP）
4. oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh（new）：qa CC-ALLTOOLS 驗收腳本（AC-250-R04 #1 PASS，#2 FAIL，3-7 SKIP，exit 1；--tools "bogus" 未列有效工具名，不符 AC-250-R04）
5. oh-my-moda/docs/qa/audit/SA-175.md（new）：QA 抽審 AUDIT PASS（29 req175 + 1 subagent 測試全綠，workspace 全過）

本機驗收（CI 仍為最終判定）：
- 工作tree 內無需 cargo check（僅文件/腳本，非 Rust 程式碼）
- CC-ALLTOOLS.sh 已實測：exit 1（#2 FAIL，不判定 PASS）
- SA-214.sh 對應 deployed binary 0.6.0-rc.2，無 scratchpad 實作，FAIL

不合併、不直接執行 gh；合併由 pr-merge.sh / 推進器依 merge-guard、CI、review 判定。
Co-Authored-By: Claude Code <noreply@anthropic.com>
