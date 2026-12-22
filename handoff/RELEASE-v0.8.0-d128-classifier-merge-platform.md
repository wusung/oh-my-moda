**Task ID:** RELEASE-v0.8.0-d128-classifier
**PR:** #617 https://github.com/wusung/oh-my-moda/pull/617
**分支：** RELEASE-v0.8.0-d128-classifier
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d128-classifier
**Head：** ed86d4e416b0c420b3dce83f842c81138d44fd7f
**標題：** D-128: 分類器回覆須恰為 allow 才放行
**開立：** task_pr.py 2026-12-22 22:32:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-128（v0.8.0 本線修正送 main）
**分支：** RELEASE-v0.8.0-d128-classifier
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/RELEASE-v0.8.0-d128-classifier
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-v0.8.0-main-prs-rel-swe-20262225.md

安全缺陷：auto mode 的權限分類器只要回覆含 `allow`、不含 `deny` 就放行，`This should not be allowed.` 也會被當成允許，命令照樣執行。

## 改動
- `classifier.rs` 的 `classify_text`（REQ-180 FR-180-13）：去掉頭尾空白、標點與 Markdown 符號後恰為 `allow` 才放行；含完整單字 `deny` 且不含 `allow` 為拒絕；其他視為無法解析，沿用現行拒絕路徑。
- `classifier/tests.rs`：單元測試；`The action is allow.` 改為斷言不放行。
- 新增 `tests/d128_classifier_exact_allow.rs`：互動模式與 `-p`，以命令是否真的執行判定。

## Commit
- 831d5636d：cherry-pick 自 8e0cd4c43（已 seal 的 v0.8.0 本線修正），無衝突。
- e9eb50cb2：只改測試一行。main 的 SA-210（2818ccb64）把提示符由 `> ` 改為 `❯ `，互動測試的等待字串隨之更新，斷言不變。
- ed86d4e41：同一個測試檔，等待提示列時 `❯ ` 或 `> ` 任一出現都算，斷言不變。本修正會挑進仍用 `> ` 的 v0.8.0、v0.9.0；測試檔與 v0.8.0 backport 分支逐位元組相同。上述本機測試結果取自前一個 commit，此 commit 以 CI 為準。

## 驗證（本機，已清除 ANTHROPIC_*、OMMD_*、CLAUDE*、MODA_*）
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`（分 lib/bins、整合、doc 三段）：2083 passed、0 failed、1 ignored。
- `module_lint.py --base main`：MODULE-LINT OK 533。

## 驗收條件
- `allow`、`Allow.`、`**allow**` 會執行；`not allowed`、`disallow`、`allow, but be careful`、`allow and deny`、`deny` 等不執行，且分類器只被詢問 1 次。

## 合併注意
PR #611（D-125）也改 `classifier.rs` 與其測試。誰後合入，誰併 main 解衝突；不得帶回「空白回覆放行」或 `contains("allow")`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #617 7a3e6ead950802cf55fc5882ba937bfabe0aab6e（pr_merge.py）
