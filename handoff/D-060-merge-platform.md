**Task ID:** D-060
**PR:** #540 https://github.com/wusung/oh-my-moda/pull/540
**分支：** D-060-swe-20262062
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0
**Head：** ce4b95a5524ef3f9319ccf218fe6064f095252be
**標題：** backport v0.8.0 與 main 對齊（重推 PR #540，純文件任務）
**開立：** task_pr.py 2026-12-21 06:29:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-060 backport v0.8.0 與 main 對齊（重推 PR #540，純文件任務）

- Task ID：D-060
- 分支：D-060-swe-20262062
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0
- 派工單：handoff/D-060-swe-20262103.md
- 本次修正：`git merge main` 將分支與目前 main（4c215d59e）對齊（不 rebase／force）；補寫 docs/notes/swe/D-060.md `## 2026-12-21 swe-20262103` 節（結果／根因／教訓）；再修正 `git merge main` 衝突解決誤保留分支舊版的問題，將 docs/qa/D-100.md、docs/test-reports/D-100.md、handoff/（D-079、PR-542、PR-546、PR-550、RELEASE-fail-v0.8.0-rc.16、RELEASE-fail-v0.9.0-rc.5）、oh-my-moda/crates/oh-my-moda-agent/src/agent.rs、oh-my-moda/crates/oh-my-moda-cli/tests/sa202_interactive_tools.rs、oh-my-moda/tests/acceptance/SA-203.sh 還原至 main 版本；PR 說明補寫純文件任務標記 `**純文件：** 是`，回應 merge-guard 規則 2 退回。不改程式碼、不改 crates/，不自行修改 handoff/（PR 紀錄由 task_pr.py 寫入，不入分支 head）。
- 原因：PR #540 merge-guard FAIL（純文件標記缺失），分類實作缺陷；本輪僅修 PR 說明與筆記，並修正 merge 衝突殘留。
- `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0 log --oneline main..HEAD`：
  ce4b95a55 D-060: 還原非筆記檔至 main 版本，使分支 tree 與 main 僅差 docs/notes/swe/D-060.md（git merge main 衝突解決誤保留分支舊版，現修正）
  529911064 D-060: 補寫 docs/notes/swe/D-060.md swe-20262103 節（PR #540 merge-guard 純文件標記修正；分支已 git merge main 對齊）
  ee7831126 Merge branch 'main' into D-060-swe-20262062
  5eb72a31b D-060: 併入 main 對齊分支；分支 tree 與 main 僅差 docs/notes/swe/D-060.md 筆記（新增 2026-12-21 swe-20262099 段，純文件任務）
  10c564c89 D-060: 將合併 main 帶入的非 D-060 變更還原到 main 版本；分支 tree 與 main 僅差 docs/notes/swe/D-060.md 筆記（純文件任務）。merge-guard 前次 FAIL 原因已修正：PR 說明註明「**純文件：** 是」。
- 本地驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 三個目標失敗（oh-my-moda-agent --lib、--test auth_status、--test sa201_paste_collapse）為 main 既有紅燈（auth 相關），與本任務無程式碼異動無關；CI 仍為最終判定。
- 驗收條件：分支 tree 與 main 僅差 docs/notes/swe/D-060.md；PR 能與 main 乾淨合併（無衝突）；不合併、不移除 worktree、不直接執行 gh，推進器後續開 review tab 與 platform 合併。

**純文件：** 是
