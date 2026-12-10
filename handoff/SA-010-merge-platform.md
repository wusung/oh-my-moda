**Task ID:** SA-010
**PR:** #37 https://github.com/wusung/oh-my-moda/pull/37
**分支：** SA-010-swe-20261226
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-20261226
**Head：** 4af7632450ab086dbd6dc3b377cb092fe3e9808a
**標題：** Redo fix resume exit code and plugin compilation
**開立：** task_pr.py 2026-12-10 10:52:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-010
Branch: SA-010-swe-20261226
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-20261226
本次修正與原因:
- 修復了誤移除的 name-based resume 功能（--resume <name>），這導致 FR-010-13 中斷且與 REQ-056 不符
- 恢復了 commit 6f7c809c 前的完整 name-based session 解析邏輯
cargo check last 5 lines:
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
git log main..HEAD:
4af76324 SA-010: Restore name-based resume functionality for --resume <name>
94cc85ae SA-010: Redo fix resume non-UUID exit code and fix plugin compilation error
6f7c809c SA-010: fix resume non-UUID exit code
驗收條件:
- AC-010-02: `--resume <valid-id>` → 載入該 session（exit 1）、`--resume <unknown-uuid>` → exit 1 (not found)、`--resume not-a-uuid` → exit 2 (invalid format).
