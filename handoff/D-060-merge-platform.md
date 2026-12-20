**Task ID:** D-060
**PR:** #540 https://github.com/wusung/oh-my-moda/pull/540
**分支：** D-060-swe-20262062
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0
**Head：** 5eb72a31b0a4064f7bb0b49367d3d062f842d250
**標題：** backport v0.8.0 與 main 對齊（重推 PR #540，純文件任務）
**開立：** task_pr.py 2026-12-21 05:58:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-060 backport v0.8.0 與 main 對齊（重推 PR #540，純文件任務）

- Task ID：D-060
- 分支：D-060-swe-20262062
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0
- 派工單：handoff/D-060-swe-20262099.md
- 本次修正：`git merge 6c9a595fe`（目前 main）將分支與目前 main 對齊（不 rebase／force）；衝突檔 docs/bootstrap/ommd-watch.md、handoff/D-060-merge-platform.md、handoff/D-060-verify-fail.md、handoff/SA-210-merge-platform.md 均以 main 版本解決，未自行改動 handoff/。分支 tree 與 main 僅差 docs/notes/swe/D-060.md 筆記（新增 `## 2026-12-21 swe-20262099` 段），不帶入其他任務變動。
- 原因：PR #540 與 main 衝突（GitHub 無法合併），且 merge-guard FAIL：task PR 不得改 handoff/（handoff/ 與 main 內容不同）；分類實作缺陷（見 handoff/D-060-verify-fail.md 重驗段）。
- 本地驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 3 個目標失敗（oh-my-moda-agent --lib auth×3、--test auth_status×3）為 main 既有紅燈；d018_input_echo 單獨執行 4 passed；本任務無程式碼異動（僅 docs/notes/swe/D-060.md），非本任務回歸；CI 仍為最終判定。
- `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0 log --oneline 6c9a595fe..HEAD`：5eb72a31b D-060: 併入 main 對齊分支；（HEAD，合併 6c9a595fe 與舊 head 10c564c89；其餘為自 710ece3f2 分叉以來的分支專屬提交，D-060 程式碼已在 main）
- 驗收條件：分支 tree 與 main 僅差 docs/notes/swe/D-060.md；PR 能與 main 乾淨合併（無衝突）；不合併、不移除 worktree、不直接執行 gh，推進器後續開 review tab 與 platform 合併。

純文件：是

🤖 Generated with [Claude Code](https://claude.com/claude-code)
