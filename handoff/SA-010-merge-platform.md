**Task ID:** SA-010
**PR:** #37 https://github.com/wusung/oh-my-moda/pull/37
**分支：** SA-010-swe-20261226
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-20261226
**Head：** 500db34e63b3767c09866e3bc65f49f269a6c856
**標題：** Redo fix resume exit code and plugin compilation
**開立：** task_pr.py 2026-12-10 11:57:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-010
Branch: SA-010-swe-20261226
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-20261226
本次修正與原因:
- 修復了誤移除的 name-based resume 功能（--resume <name>），這導致 FR-010-13 中斷且與 REQ-056 不符
- 恢復了 commit 6f7c809c 前的完整 name-based session 解析邏輯
- 修復了 plugin.rs 中的類型不匹配錯誤（safe_enclosed_name 需要 &str 而不是 Cow<'_, str>）
- 修復了 render.rs 中多餘的閉合大括號
- 修復了 render.rs 中缺少的 interactive_tty 函數導入
- 修復了 agent/lib.rs 中缺少的 interactive_tty 公開導出
- 修復了 resume 功能的退出碼：--resume <non-uuid> 現在正確返回 exit code 2（以前錯誤返回 1）
cargo check last 5 lines:
  |
help: consider removing the dependency on `crossterm`
warning: unused dependency `markdown`
 --> crates/oh-my-moda-ui/Cargo.toml:9:1
  |
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
git log main..HEAD:
500db34e SA-010: Fix resume non-UUID exit code and plugin compilation error
19e4d73e SA-010: Fix resume non-UUID exit code and plugin compilation error
4af76324 SA-010: Restore name-based resume functionality for --resume <name>
94cc85ae SA-010: Redo fix resume non-UUID exit code and fix plugin compilation error
6f7c809c SA-010: fix resume non-UUID exit code
驗收條件:
- AC-010-02: `--resume <valid-id>` → 載入該 session（exit 1）、`--resume <unknown-uuid>` → exit 1 (not found)、`--resume not-a-uuid` → exit 2 (invalid format).
