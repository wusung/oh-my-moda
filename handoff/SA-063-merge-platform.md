**Task ID:** SA-063
**PR:** #32 https://github.com/wusung/oh-my-moda/pull/32
**分支：** SA-063-swe-20261215
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-20261215
**Head：** 49b743ed7c23ead910ff0357155c25e97f2ddabf
**標題：** Redo Fix plugin init command to use ~/.claude/skills/ as default directory and validate command to exit with code 1 on failure
**開立：** task_pr.py 2026-12-10 05:50:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-063-swe-20261215
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-20261215
/home/ubuntu/Workspace/oh-my-moda/handoff/SA-063-swe-20261215.md
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-20261215 log --oneline main..HEAD
49b743ed SA-063: Fix plugin init command to use ~/.claude/skills/ as default directory and validate command to exit with code 1 on failure
60f5100e SA-063: Fix plugin init command to use ~/.claude/skills/ as default directory when no directory is specified
Fixed the plugin init command to use ~/.claude/skills/ as the default directory when no directory is specified, instead of the current directory. This ensures that plugins created with `ommd plugin init <name>` are placed in the correct location where they can be automatically loaded by ommd.
Also fixed the validate command to exit with code 1 on failure (both when validation returns an error and when the plugin path does not exist).

**已合入：** PR #32 c9555bf339c5af6ffeac7fc4c24bc021f63a5557（pr_merge.py）
