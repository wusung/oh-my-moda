**Task ID:** REVERT-043-coord
**PR:** #44 https://github.com/wusung/oh-my-moda/pull/44
**分支：** REVERT-043-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-062-revert43
**Head：** 97309f961f211ecc30b91b3fd8ee795d11fcedf7
**標題：** Revert #43（SA-062 刪除 main 既有功能）
**開立：** task_pr.py 2026-12-10 12:48:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** REVERT-043
**分支：** REVERT-043-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-062-revert43

撤回 PR #43（SA-062，合併 commit 964c4283）。該 PR 的 merge-guard 為 FAIL（12:46 已退回 swe），仍於 12:46:39 被合入 main。

**#43 刪除了 main 既有功能**：main.rs 淨刪 1046 行，包含 `--permission-mode` 參數與 parse_permission_mode、`--vscode-insiders` 模式與整個內建編輯器（EditorState、SyntaxThemes、handle_*_mode）；另新增寫死的「Welcome to Claude Code!」歡迎框（品牌冒用）。CI 通過只代表能編譯，不代表功能保留。

SA-062 回到退回狀態，由 swe 以 git merge main 重做衝突解決後重開 PR。

```
 handoff/SA-062-swe-1229.md                        |   57 +-
 oh-my-moda/crates/oh-my-moda-agent/src/session.rs |    7 +-
 oh-my-moda/crates/oh-my-moda-cli/src/main.rs      | 1098 ++++++++++++++++++++-
 3 files changed, 1068 insertions(+), 94 deletions(-)
```

**已合入：** PR #44 b43d103238aaf0663e632d33b9f9a83ddb399a08（pr_merge.py）
## 封存（lead，2026-12-10）
理由：分支 REVERT-043-coord 已合入 main (見 commit b43d1032)，無需保留合併單。
