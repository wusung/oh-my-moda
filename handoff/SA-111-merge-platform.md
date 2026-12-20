**Task ID:** SA-111
**PR:** #535 https://github.com/wusung/oh-my-moda/pull/535
**分支：** SA-111-swe-20262057
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20262057
**Head：** 8677864196ea7246f68e7d1c5683a93864b3083a
**標題：** Redo 自動 recap 接上終端焦點偵測與 sessionRecap 開關（修正 merge-guard FAIL，handoff/ 與 main 對齊）
**開立：** task_pr.py 2026-12-21 03:12:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-111
**分支:** SA-111-swe-20262057
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20262057

本次修正（解 PR #535 兩項退回，SA-111-verify-fail.md，分類皆為實作缺陷；最新條目為 PR #535 與 main 衝突，head e7da5c7fc 已過期）：

1. 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20262057` 執行 `git merge main` 併入 main（不 rebase／force），解 PR #535 與 main 的衝突；合併提交 5d83fde25，並補 2026-12-21 swe-20262083 swe 筆記 867786419（結果／根因／教訓，與修正同一輪）。
2. handoff/ 與 main 保持一致：task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）。`git diff main --stat -- handoff/` 為空；branch 上不夾帶非本任務檔。
3. 本地 `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 僅 auth_status（憑證/ENV）、oh-my-moda-agent --lib（auth/loop，無模型端點）與 d018_input_echo 互動測試抖動失敗，皆已在 main 上復現相同環境失敗，與 SA-111 recap 變更無關；CI 仍為最終判定。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20262057 log --oneline main..HEAD`：
867786419 SA-111: 補提交 docs/notes/swe/SA-111.md 2026-12-21 swe-20262083 swe 筆記（結果／根因／教訓，與前述 merge 同一輪）
5d83fde25 SA-111: 以 git merge main 併入 main，解 PR #535 與 main 的衝突（handoff/ 以 main 版本為準），並補 2026-12-21 swe-20262083 筆記（結果／根因／教訓）; 本地 check 通過，test 僅預先存在的環境失敗
e7da5c7fc SA-111: 修正 PR #535 merge-guard FAIL（branch handoff/ 與 main 保持一致，task PR 不動 handoff/），並補 2026-12-21 swe-20262080 筆記（結果／根因／教訓）; 本地 check 通過，test 僅預先存在的環境失敗
16280c19d SA-111: 以 git merge main 併入 main，解 PR #535 與 main 的衝突（handoff/ 以 main 版本為準，branch 不動 handoff/）
3ac22943e SA-111: 修正 PR 紀錄 handoff/SA-111-merge-platform.md，移除 merge 衝突標記，head 對準 7f45f6d93
7f45f6d93 SA-111: 補 2026-12-21 swe-20262075 筆記（結果／根因／教訓）
c5e777efe SA-111: 以 git merge main 併入 main，解 PR #535 與 main 的衝突
b9aea8af6 SA-111: 同步 PR 紀錄 head 至 747d01498（task_pr.py 已改寫主 tree 的 handoff/SA-111-merge-platform.md）
747d01498 SA-111: 以 git merge main 解 PR #535 與 main 的衝突，並同步 swe 筆記
cf2d57541 SA-111: Redo 自動 recap 接上終端焦點偵測與 sessionRecap 開關

驗收條件（docs/acceptance/SA-111.md，PM 2026-12-20 08:55）：
- AC-092-01：≥3 回合、閒置 ≥3 分、切走終端機再切回 → 出現一行 `※ recap: …`（≤400 字）；再切走切回不重複。
- AC-092-02：<3 回合時切走切回不顯示。
- AC-092-03：`/recap` 立即輸出摘要，≤400 字。
- AC-092-04：`/config sessionRecap off` 後閒置切回不顯示；`/config sessionRecap on` 後恢復。
- AC-092-05：`-p` 不出現 recap（未改非互動路徑）。

未做（範圍外）：FR-092-05（Slack／Teams／雲端排程來源只回 notice；ommd 無這些來源，依 backlog REQ-090 條件相依可略過）。

**已合入：** PR #535 ea0ee044b6ec7059ea68e65387f3cc678babee45（pr_merge.py）
