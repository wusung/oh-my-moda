**Task ID:** SA-010
**PR:** #37 https://github.com/wusung/oh-my-moda/pull/37
**分支：** SA-010-swe-20261226
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-20261226
**Head：** 42c390e6bf9d2eb7bbd3f9875c1dd0665f5a26a4
**標題：** Redo fix resume exit code and plugin compilation
**開立：** task_pr.py 2026-12-13 05:30:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-010
Branch: SA-010-swe-20261226
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-20261226
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-swe-20261276.md
Verify-fail: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-010-verify-fail.md

本次修正與原因:
- 併 main 解衝突（不 rebase）：修復 plugin.rs、tool_render.rs、main.rs、render.rs 的合併衝突
- plugin.rs：zip 9 中 ZipFile::name() 回傳 Result<Cow<str>>，改用 let Ok(name) = entry.name() else { continue; } 解開，並將 &str 傳入 safe_enclosed_name（先前誤傳 Result 導致型別不匹配、CI build 失敗）
- tool_render.rs：將 interactive_tty 由 pub(crate) 改為 pub，使 crates/oh-my-moda-cli/src/render.rs 與 agent/lib.rs 跨 crate 引用與重新導出
- render.rs：採用 main 端的 interactive() 與 prompt() 輔助函數
- main.rs：保留 --resume <id|name> 正確邏輯（FR-010-11/12/13）：有效 UUID 載入 session（不存在 exit 1）、非 UUID 名稱且名稱命中 0 筆時 exit 2、名稱命中多筆時 exit 2；--resume <unknown-uuid> 保持 exit 1

git log main..HEAD:
42c390e6 SA-010: Merge main, resolve build conflicts, fix resume/exit codes and plugin compilation
be2384a1 SA-010: Fix plugin compilation (safe_enclosed_name &str) and export interactive_tty (pub) for render.rs/lib.rs
9470fba7 SA-010: fix session resume exit code for zero name matches (FR-010-13) Change exit code from 1 to 2 when session not found by name (hits.len() == 0)
919ca7cf SA-010: Fix resume exit codes for invalid UUID and name-based cases
c1c56ba7 SA-010: Verify exit codes for resume command (no functional change)
500db34e SA-010: Fix resume non-UUID exit code and plugin compilation error
19e4d73e SA-010: Fix resume non-UUID exit code and plugin compilation error
4af76324 SA-010: Restore name-based resume functionality for --resume <name>
94cc85ae SA-010: Redo fix resume non-UUID exit code and fix plugin compilation error
6f7c809c SA-010: fix resume non-UUID exit code

驗收條件:
- AC-010-02: `--resume <valid-id>` → 載入該 session（exit 1）、`--resume <unknown-uuid>` → exit 1 (not found)、`--resume not-a-uuid` → exit 2 (invalid format).
