**Task ID:** RELEASE-v0.8.0-d122-test
**PR:** #618 https://github.com/wusung/oh-my-moda/pull/618
**分支：** RELEASE-v0.8.0-d122-test
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d122-test
**Head：** 1a5985684cefe2afbd10dc8a5196aafc619f0a6a
**標題：** D-122: 補互動輸入遺失一行的回歸測試
**開立：** task_pr.py 2026-12-22 22:33:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-122（v0.8.0 本線修正送 main）
**分支：** RELEASE-v0.8.0-d122-test
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d122-test
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-main-prs-rel-swe-20262225.md

只有測試檔。產品碼修正（讀行前先取焦點監看留下的 pending）main 已有（`line_input.rs` 的 `read_raw_line_with_pending`），這裡補上回歸測試，避免退步。

## 改動
新增 `oh-my-moda/crates/oh-my-moda-cli/tests/d122_lost_line_after_recap.rs`：以 PTY 驅動 `ommd --interactive`，由本機 stub 核對滿 3 回合後的輸入不遺失、不重複。情境：預設設定 6 行、第 4 行 `/config`、`sessionRecap` 關閉、一般貼上 5 行、bracketed paste 5 行。

## Commit
- 026250909：cherry-pick 自 6052d3633（已 seal 的 v0.8.0 本線測試），無衝突。
- 062bb7fc1：只改一行。main 的 SA-210（2818ccb64）把提示符由 `> ` 改為 `❯ `，等待字串隨之更新，斷言不變。
- 1a5985684：同一個測試檔，等待提示列時 `❯ ` 或 `> ` 任一出現都算，斷言不變。本修正會挑進仍用 `> ` 的 v0.8.0、v0.9.0；測試檔與 v0.8.0 backport 分支逐位元組相同。上述本機測試結果取自前一個 commit，此 commit 以 CI 為準。

## 驗證（本機，已清除 ANTHROPIC_*、OMMD_*、CLAUDE*、MODA_*）
- `cargo check --workspace --tests`：通過。
- `cargo test -p oh-my-moda-cli --test d122_lost_line_after_recap`：更新等待字串前 5 項都因「提示列未出現」失敗；更新後連跑 3 次皆 5 passed、0 failed。只加一個測試檔，依交接單沒有跑完整測試。
- `module_lint.py --base main`：MODULE-LINT OK。

## 驗收條件
五個情境的每一行輸入都恰好送達一次，`/config` 會執行，`/exit` 正常結束。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #618 6f45ab891c41339bcb417cd91828743f941686c5（pr_merge.py）
