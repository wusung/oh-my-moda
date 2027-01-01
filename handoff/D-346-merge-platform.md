**Task ID:** D-346
**PR:** #1140 https://github.com/wusung/oh-my-moda/pull/1140
**分支：** D-346-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-346-swe-20262775
**Head：** 33c307934d897c57e48449f53cefd09e4168dd6d
**標題：** [D-346] 以 git merge main 解決 PR #1140 與 main 的合併衝突
**開立：** task_pr.py 2027-01-01 23:48:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-346
**分支:** D-346-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-346-swe-20262775
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-346-swe-20263001.md

## 本次修正

PR #1140 與 main 衝突（退回原因：衝突，參 handoff/D-346-verify-fail.md，head 55a4469862）。於工作樹內執行 `git merge main --no-commit`（不 rebase、不 force push），主線自動合併大部分檔；僅 `oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_permission.rs` 需手動解衝突（同時保留分支的 `use super::permission_request;` 與 main 的 `use super::plan_gate::PlanWrite;`），`tests/it/main.rs` 與 `crates/oh-my-moda-hooks/src/hook/permission_request.rs` 已自動合併。合併後編譯發現 `on_prompt_permission(mode, prompts, deny_instead_of_prompting, &ctx.mapped, ...)` 漏傳 `asks_hook`（本分支為 6 引數），已補傳，否則 denyInsteadOfPrompting 遇到有 PermissionRequest hook 的情境會錯誤拒絕而非轉詢問；cargo check -p oh-my-moda-cli --tests 通過。未改動任務原始邏輯。與筆記 docs/notes/swe/D-346.md（## 2027-01-01 swe-20263001）同一 commit。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-346-swe-20262775 log --oneline main..HEAD`:

```
33c307934d D-346: 修正合併後 tool_permission.rs on_prompt_permission 傳參數
621456f2e7 D-346: 以 git merge main 解決 PR #1140 與 main 的合併衝突
55a4469862 Merge branch 'main' into D-346-swe-20262775
f3bec69068 D-346: 以 git merge main 解決 PR #1140 與 main 的合併衝突
f1c9f7a36c Merge branch 'main' into D-346-swe-20262775
5af4e503e7 D-346: 以 git merge main 解決 PR #1140 與 main 的合併衝突
4374cf62ac D-346: 併入 main 並解決 PR #1140 與 main 的合併衝突
a01bc23055 Merge branch 'main' into D-346-swe-20262775
8fba7d30a7 D-346: 解決 PR #1140 與 main 的合併衝突
5cd47e2578 Merge branch 'TESTLIST-anchors' into D-346-swe-20262775
948918a4be Merge branch 'main' into D-346-swe-20262775
6df69ddafc Merge branch 'main' into D-346-swe-20262775
3f613a58b7 Merge branch 'main' into D-346-swe-20262775
ff38055136 Merge branch 'main' into D-346-swe-20262775
6ec467c0f1 D-346: 命中 ask 規則的情境比對拒絕與原因
0eb2f99703 Merge branch 'main' into D-346-swe-20262775
1c8e26f1ac D-346: denyInsteadOfPrompting 加 ask 規則的案例只比對拒絕與原因
65657f7d35 Merge branch 'main' into D-346-swe-20262775
3d1c1fbcc5 D-346: 沒有人回答時也執行 PermissionRequest hook
c577bbf0f6 D-348: PermissionRequest 多個 allow 採最先完成的那一個
```

## 驗收條件

- PR 與 main 不再衝突，可合併（merge-guard 通過）
- oh-my-moda-cli `sa346_`：QUICK PASS，145 passed（GitHub run 53160499369）
- oh-my-moda-hooks `--lib`：QUICK PASS，255 passed（GitHub run 53160962865）

不自行 `gh`、不合併、不移除 worktree；開出 PR 後由推進器開 review tab 審查，合併由 pr-merge.sh 執行。
