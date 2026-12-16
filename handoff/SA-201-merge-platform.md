**Task ID:** SA-201
**PR:** #111 https://github.com/wusung/oh-my-moda/pull/111
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** c8cc6468495f9aaa9915ebaf421870959c08b22b
**標題：** 修正模組化 lint 違規，使 CI job=lint 通過（REQ-201 paste collapsing）
**開立：** task_pr.py 2026-12-16 12:31:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**分支:** SA-201-swe-20261286（base main）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261456.md

本次修正與原因：
- PR #111 最新 CI（run 49456715281, job=lint）於舊 head b7bd39aa 退回：module_lint FAIL，args.rs 804 行 > 800（新違規，不在基準內）；main.rs 250 行 > 基準 249（基準內項目變大）。
- 本輪在 worktree 執行 `git merge main`（不 rebase／force），新 head c8cc6468，HEAD 現為 main 祖先，PR 與 main 不再衝突；合併後 args.rs 已回到 791 行（≤800）：本分支先前將 `parse_tools`/`valid_builtin_tool_names` 遞入 args.rs 之做法随合併還原，`--tools` 未知工具名 fail-closed 驗證一併恢復。
- main.rs 移除多餘空行，250→248 行，低於基準 249，消除 FAIL；同一 commit 以 `module_lint --write-baseline` 下修基準（main.rs 249→248，interactive_loop 298→289，僅下修），並附 docs/notes/swe/SA-201.md 本輪筆記。
- 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全綠（0 failed）；CI 仍為最終判定。

`git log --oneline main..HEAD`：
c8cc6468 SA-201: 修正模組化 lint 違規，使 CI job=lint 通過（REQ-201 paste collapsing）
0cae8117 Merge branch 'main' into SA-201-swe-20261286
b7bd39aa SA-201: 合併 main 解 PR #111 與 main 衝突，重推供 review（REQ-201 paste collapsing）
96de112d SA-201: 修正 CI 建構失敗（paste collapsing REQ-201）
20b61d43 SA-201: 合併 main 解合入衝突並補 2026-12-14 swe-20261324 筆記
1ae97a6d Merge branch 'main' into SA-201-swe-20261286
e8ab2730 SA-201: 修正 paste_session 移動後再使用導致 cargo build 失敗
0edb5101 SA-201: 修正 PR #97 退回項目並合併 main 解合入衝突
3c8a54ed SA-201: 補 pty 整合測試並重推 PR #97（AC-201-10）
5fc57537 Merge branch 'main' into SA-201-swe-20261286
e8214941 SA-201: 修正 paste 模組編譯錯誤與模組化 lint 違規
727b695a SA-201: 修正貼上輸入被拆分為多次提交
84f4e5de Merge branch 'main' into SA-201-swe-20261286
936a5a06 SA-201: 合併 main 解 PR #97 衝突（--paste-cache-dir 與 main 端 --max-turns 並存），重推同一張 PR
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

驗收條件（REQ-201，見 handoff/SA-201-merge-platform.md）：AC-201-01～AC-201-10。本輪僅修 lint 閘門，不改變貼上折疊行為；AC-201-01/03/05/06 的 pty 整合測試（oh-my-moda/tests/acceptance/sa201_paste_collapse.rs，本機 4/4 全綠）維持不變，供 CI 重新判定。

**已合入：** PR #111 7caadfae1f3c5c18f63d75a4922ab0ffd8a46308（pr_merge.py）
