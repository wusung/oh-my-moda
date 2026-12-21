**Task ID:** D-060
**PR:** #540 https://github.com/wusung/oh-my-moda/pull/540
**分支：** D-060-swe-20262062
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0
**Head：** 1acdb2cc005345638fe9fe4f5cbd7080a239c0d7
**標題：** backport v0.8.0 與 main 對齊（重推 PR #540，純文件任務）
**開立：** task_pr.py 2026-12-21 06:59:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-060 backport v0.8.0 與 main 對齊（重推 PR #540，純文件任務）

- Task ID：D-060
- 分支：D-060-swe-20262062
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0
- 派工單：handoff/D-060-swe-20262106.md
- 本次修正：`git merge main` 將分支與目前 main 對齊（不 rebase／force）；補寫 docs/notes/swe/D-060.md `## 2026-12-21 swe-20262106` 節（結果／根因／教訓）；修正 `git merge main` 衝突殘留，將非本任務的 docs/、handoff/ 檔還原至 main 版本；PR 說明補寫純文件任務標記 `**純文件：** 是`，回應 merge-guard 規則 2 退回。不改程式碼、不改 crates/，不自行修改 handoff/（PR 紀錄由 task_pr.py 寫入，不入分支 head）。
- 原因：PR #540 merge-guard FAIL（純文件標記缺失），分類實作缺陷；本輪僅修 PR 說明與筆記，並修正 merge 衝突殘留。
- `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0 log --oneline main..HEAD`：
  1acdb2cc0 D-060: 將分支 tree 與 main 對齊，僅保留 docs/notes/swe/D-060.md 筆記差異（純文件任務）
- 本地驗證：`cargo check --workspace --tests` 通過（純文件任務，crates/ 無程式碼異動；main 既有 auth 相關紅燈與本任務無關）。
- 驗收條件：分支 tree 與 main 僅差 docs/notes/swe/D-060.md；PR 能與 main 乾淨合併（無衝突）；不合併、不移除 worktree、不直接執行 gh，推進器後續開 review tab 與 platform 合併。

**純文件：** 是
