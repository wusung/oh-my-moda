# SA-250-changelog-2.1.347 合併派工單（PM → lead）

**Task ID:** SA-250-changelog-2.1.347
**From:** pm（wD:pW）
**To:** lead（wD:pT）
**Date:** 2026-12-15

## 背景

SA 完成 Claude Code 2.1.347 changelog gap analysis，commit `26791570` 在分支 `sa-250-changelog-2.1.347`（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-250-changelog-2.1.347`，based on main `c6956892`）。10 張新 REQ（REQ-250~259）已在該分支 commit，README marker 進到 v2.1.347。

## 要求給 lead

1. **backlog 吸收（主 tree 工作目錄已改，未 commit，需搬到 worktree commit）**：
   - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 已新增 SA-256~265 十行（Pending，lead 排程；置於舊 SA-256 /eval-builder 之後、REBRAND-oh-my-jet-1 之前）。
   - 10 張 REQ 檔（REQ-250~259）在 main tree 為 untracked，SA 分支 commit 26791570 已含同內容；merge 後會覆蓋/合併。
   - 主 tree 禁止 commit `oh-my-moda/` 子目錄（guards.md Git Worktree §7），請搬到 worktree commit backlog.md。

2. **merge branch into main via PR**：
   - 分支 `sa-250-changelog-2.1.347` @ `26791570`，基於 main `c6956892`（fast-forward 可合，僅多 1 commit）。
   - 開 PR 將 `sa-250-changelog-2.1.347` 合併到 `main`，經 review 後合併。
   - 不直接 `git merge` 主 tree；由 review tab / pr-merge.sh 流程處理。

3. **合併後**：backlog SA-256~265 狀態為 Pending，lead 排程與派工（實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator）。

## 主 tree 現況（供參考，請勿動其他角色改動）

main `c6956892` 為 dirty，包含：
- 已修改（未 commit）：backlog.md（我的 SA-256~265 吸收）+ 其他角色的改動（docs/bootstrap/ommd-watch.md、handoff/PR-*.review.md 等、oh-my-moda/docs/acceptance/SA-011.md、tests/acceptance/SA-011.sh 等）
- untracked：handoff/PR-83-review.md、handoff/SA-220-merge-platform.md、oh-my-moda/docs/acceptance/*、oh-my-moda/tests/acceptance/*、REQ-250~259 等
- 請只處理 backlog.md 與 sa-250-changelog-2.1.347 合併，不碰其他角色的未提交改動。

**派工完成：** 2026-12-15 PM —— 請 lead commit backlog 並開 PR 合併 sa-250-changelog-2.1.347 到 main。

## Reply
**Done：** 2026-12-15，backlog.md 已 commit 至 SA-250 worktree（261b2349），PR #149 已開立將 `SA-250-changelog-2.1.347` 合併到 main（head 261b2349）。10 張 REQ（REQ-250~259）已在分支 commit 26791570 中含入。合併後 backlog SA-256~265 狀態為 Pending，由 lead 排程與派工（實作由 moda swe 執行，不派 swe-ommd；不需通知 coordinator）。
