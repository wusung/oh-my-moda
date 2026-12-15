**Task ID:** REBRAND-oh-my-jet-1
**PR:** #155 https://github.com/wusung/oh-my-moda/pull/155
**分支：** REBRAND-oh-my-jet-1-swe-20261384
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384
**Head：** 19f94deb5506caad38542d61e477193ac507481b
**標題：** 商標重新命名第一批 oh my moda → oh my jet
**開立：** task_pr.py 2026-12-15 09:51:38（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** REBRAND-oh-my-jet-1
**Branch:** REBRAND-oh-my-jet-1-swe-20261384
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384
**Handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-swe-20261384.md

## 本次修正
PR #155 與 main 衝突，GitHub 無法合併，推進器退回（退回原因：衝突；見 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-verify-fail.md）。在 worktree 內執行 `git merge main` 解衝突（不 rebase）：`oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs` 採 main 版本，歡迎框標題由 `welcome.rs` 的 `PRODUCT_NAME = "oh my jet"` 產生，不再顯示「Welcome to Claude Code!」（REQ-249 FR-249-02）；本任務「歡迎框不再顯示 Claude Code」的重新命名意圖已達成。新增 `docs/notes/swe/REBRAND-oh-my-jet-1.md` 筆記（結果／根因／教訓，各一節，僅事實）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384 log --oneline main..HEAD`：
19f94deb REBRAND-oh-my-jet-1: 解決與 main 衝突，歡迎框標題維持 oh my jet，新增 swe 筆記
fdce6fcb REBRAND-oh-my-jet-1: 商標重新命名第一批，oh my moda -> oh my jet

## 驗收條件（維持原 PR #155 說明）
- 產品顯示名稱、歡迎框標題已改為 oh my jet；不再顯示「Welcome to Claude Code!」。
- `--version` 輸出 `oh-my-moda-cli <version>`（crate 名，第二批不變）。
- `docs/usage.md` 已全用 `ommd`，無 `oh my moda` / `Welcome to Claude Code` 品牌字串。
- `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（642 passed / 0 failed）。
- task PR 已重推，同一張 PR #155 更新，重新 review。

不合併、不移除 worktree、不直接執行 gh，由推進器後續處理。
