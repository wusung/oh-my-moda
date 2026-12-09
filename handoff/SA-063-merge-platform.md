**Task ID:** SA-063
**PR:** #32 https://github.com/wusung/oh-my-moda/pull/32
**分支：** SA-063-swe-20261215
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-20261215
**Head：** 60f5100e5685022c32c58d88be8cf45c2913fa9c
**標題：** Redo Fix plugin init command to use ~/.claude/skills/ as default directory when no directory is specified
**開立：** task_pr.py 2026-12-10 05:17:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-063-swe-20261215
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-20261215
/hom/ubuntu/Workspace/oh-my-moda/handoff/SA-063-swe-20261215.md
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-063-swe-20261215 log --oneline main..HEAD
60f5100e SA-063: Fix plugin init command to use ~/.claude/skills/ as default directory when no directory is specified
Fixed the plugin init command to use ~/.claude/skills/ as the default directory when no directory is specified, instead of the current directory. This ensures that plugins created with `ommd plugin init <name>` are placed in the correct location where they can be automatically loaded by ommd.
