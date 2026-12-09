**Task ID:** FIX-CI-MAIN-001
**PR:** #29 https://github.com/wusung/oh-my-moda/pull/29
**分支：** FIX-CI-MAIN-001-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord
**Head：** 5e50519460c6c36e12396e657787e5bff21fa5b3
**標題：** FIX-CI-MAIN-001（積存合併單轉換）
**開立：** task_pr.py 2026-12-10 05:05:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** FIX-CI-MAIN-001
**分支：** FIX-CI-MAIN-001-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord
**原合併單：** /home/ubuntu/Workspace/oh-my-moda/handoff/FIX-CI-MAIN-001-merge-platform.md（PR-PER-TASK 積存合併單轉換；未經 platform 批次；舊單的豁免標記不沿用）
**backlog：** （查不到）

## commit（git log --oneline main..分支）
```
5e505194 FIX-CI-MAIN-001: retry skill spawn on ETXTBSY; gate unix-only code for windows-build
```

## 變更摘要（git diff --stat main...分支）
```
 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs       | 14 +++++++--
 oh-my-moda/crates/oh-my-moda-agent/src/skills.rs      | 75 ++++++++++++++++++++++++++++++++++++++++++++--
 oh-my-moda/crates/oh-my-moda-agent/src/tool_render.rs |  3 +-
 oh-my-moda/crates/oh-my-moda-cli/Cargo.toml           |  4 ++-
 oh-my-moda/crates/oh-my-moda-cli/src/main.rs          | 96 +++++++++++++++++++++++++++++++++--------------------------
 5 files changed, 141 insertions(+), 51 deletions(-)
```
