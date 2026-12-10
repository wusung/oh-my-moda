**Task ID:** SA-010
**PR:** #37 https://github.com/wusung/oh-my-moda/pull/37
**分支：** SA-010-swe-20261226
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-20261226
**Head：** 94cc85ae7fbba1d4e7ecee9c99f1e38bf6cdffde
**標題：** Redo fix resume exit code and plugin compilation
**開立：** task_pr.py 2026-12-10 09:55:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-010
Branch: SA-010-swe-20261226
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-20261226
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-swe-20261226.md
cargo check last 5 lines:
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
git log main..HEAD:
94cc85ae SA-010: Redo fix resume non-UUID exit code and fix plugin compilation error
6f7c809c SA-010: fix resume non-UUID exit code
修正說明:
- 修正 `--resume <non-uuid>` 的 exit code 從 1 改為 2（符合 FR-010-12 和 AC-010-02）。
- 修正 plugin.rs 中的編譯錯誤（entry.name() 返回 Result，需要處理錯誤）。
驗收條件:
- AC-010-02: `--resume <valid-id>` → 載入該 session（exit 1）、`--resume <unknown-uuid>` → exit 1 (not found)、`--resume not-a-uuid` → exit 2 (invalid format).
