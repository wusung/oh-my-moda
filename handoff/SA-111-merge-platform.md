**Task ID:** SA-111
**PR:** #535 https://github.com/wusung/oh-my-moda/pull/535
**分支：** SA-111-swe-20262057
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20262057
**Head：** 3ac22943e5775b7472b24a9893cae322521d9908
**標題：** Redo 自動 recap 接上終端焦點偵測與 sessionRecap 開關
**開立：** task_pr.py 2026-12-21 01:52:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-111
**分支:** SA-111-swe-20262057
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20262057
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-111-swe-20262057.md
**REQ:** docs/requirements/sa/REQ-092-session-recap.md

本次修正（解 PR #535 兩項退回，SA-111-verify-fail.md）：

1. `git merge main` 併入 main（不 rebase／force），解 PR #535 與 main 的衝突；唯一內容衝突於 `oh-my-moda/crates/oh-my-moda-ui/src/stdin_gate.rs` 的 `has_pending()` 註解，已保留 REQ-092 與 REQ-091 說明。
2. 本地 `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast`：唯 `oh-my-moda-cli --test auth_status`（3）、`--test sa074_run_loop`（1）、`oh-my-moda-agent --lib` auth/loop_（4）失敗，皆為本機環境（無憑證／無模型端點），與 SA-111 變更無關（前述檔皆非本任務異動，cf2d57541 未碰過）；CI 仍為最終判定。
3. 同步寫入 `docs/notes/swe/SA-111.md` 2026-12-21 swe-20262075 筆記（結果／根因／教訓）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-111-swe-20262057 log --oneline main..HEAD`：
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
