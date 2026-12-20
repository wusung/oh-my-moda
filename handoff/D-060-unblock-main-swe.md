**Task ID:** D-060（Redo PR #514，解 main CI 互鎖）
**From:** lead
**To:** 下一個空出的 swe（label 由 lead 開 tab 時填：見本單 Reply 首行）
**日期：** 2026-12-20
**Worktree（沿用，不另開）：** /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003（分支 D-060-swe-20262003，head 2a49387c8＝PR #514）

## 問題：main CI 互鎖
main 的 build-test 是紅的，兩個修正 PR 各自卡在對方修的測試上，誰都合不進去：
- PR #513（MAIN-CI-fail-b3edeebdc874，head d4996a03d）修好 d057／sa104／sa133／sa202 共 13 個測試；但 CI 仍失敗在 d060_max_tokens 的 5 個測試（cli a/b/d、model f_moda×2），那 5 個由 #514 修（run 50607558207）。
- PR #514（D-060 Redo，head 2a49387c8）修好 d060；但 CI 仍失敗在 #513 要修的 13 個測試（run 50611516180）。
- 其他所有 task PR 也都因此被判「多分支共同失敗」而 WAIT，詳見 /home/ubuntu/Workspace/oh-my-moda/handoff/CI-shared-fail-lead.md。

## lead 裁決（技術）
把 #513 的分支併進 #514 的分支，讓 #514 一次轉綠。

- lead 已預先試併，結果乾淨：`git merge-tree --write-tree d4996a03d 2a49387c8` 沒有衝突。
- #514 合入 main 後，#513 的 commit 已經在 main 上，GitHub 會把 #513 標成已合併。MAIN-CI-fail-b3edeebdc874 的 commit 也會隨之進 main。
- 不改任何實作或測試內容，只做 merge。

## Steps（每步：tool＋絕對路徑＋動作＋證據）
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md` 與 `/home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003/docs/notes/swe/D-060.md`（有就讀）。證據：回覆 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h`、`wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003 status --short | wc -l`，要是 0。不是 0 就停下回報 lead。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003 merge --no-edit MAIN-CI-fail-b3edeebdc874-swe-20262007`，再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003 merge --no-edit main`。兩次都不得有衝突；有衝突就 `git merge --abort` 並回報 lead，不要自行解。證據：`git -C … log --oneline -3`。
4. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/D-060-swe-20262003/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -3`，再跑 `cargo test --workspace --no-fail-fast 2>&1 | rg "test result|FAILED|panicked" | tail -30`（cargo 同時最多 2 個）。期望 d057／sa104／sa133／sa202／d060 全綠；PTY 類測試如果間歇失敗，單獨重跑並記錄。證據：貼尾端輸出。
5. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-060 --body-file -`。stdin 寫 PR 說明：本次只併入 MAIN-CI-fail-b3edeebdc874 分支（#513）與 main，用來解 CI 互鎖，不改內容；附 merge commit hash 與 cargo 結果。證據：TASKPR OPEN 行。
6. 在本單 Reply 寫 head hash。**開 PR 之後不要再改本檔。**

## 不要做
不改實作與測試內容、不合併 PR、不移除 worktree、不 git fetch／push／stash、不用 `origin/…`、不讀印金鑰檔、不碰真實 `~/.ommd/settings.json`／`~/.claude.json`、不改 backlog、不動 #513 的分支。

## Reply
