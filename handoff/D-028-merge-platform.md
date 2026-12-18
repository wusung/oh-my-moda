**Task ID:** D-028
**PR:** #309 https://github.com/wusung/oh-my-moda/pull/309
**分支：** D-028-swe-20261684
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-028-swe-20261684
**Head：** a2ad029e1c28ecd49f3b1728d2c4bdc62a1b260b
**標題：** 修正 worktree 隔離 cwd 偵測誤封測試存取（D-028 修正輪）
**開立：** task_pr.py 2026-12-18 12:05:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-028
**Branch:** D-028-swe-20261684
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-028-swe-20261684/oh-my-moda
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-028-swe-20261684.md
**Verify-fail:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-028-verify-fail.md

## 本次修正
修正 D-028（PR #309，原 head 5f2fa7897）CI FAIL 的回退。worktree_access::current_worktree_root() 在無 state 檔時，以 cwd 的 git rev-parse --show-toplevel 偵測並綁定 worktree 根；cargo 測試程序與其 spawn 子程序（ommd）的 cwd 位於 worktree 內，致 is_path_allowed 將 /tmp、/、/nonexistent 等判為跨工作樹並拒絕，造成 CI NEWFAIL 六項（boot2_tool_loop ac1/ac3 兩組、d023_interactive_tool_rendering ac200_02、loop_ test_no_progress、test_plan_mode readonly）。

修改：
- oh-my-moda/crates/oh-my-moda-cli/tests/boot2_tool_loop.rs：spawn 子程序 cwd 設為測試專用 /tmp 目錄（非 git repository，與 permissions_noninteractive.rs 作法一致）。
- oh-my-moda/crates/oh-my-moda-cli/tests/d023_interactive_tool_rendering.rs：pty 子程序在 execve 前 chdir 至 /tmp 家目錄。
- oh-my-moda/crates/oh-my-moda-agent/src/loop_/tests.rs：no-progress 測試命令由 find / -maxdepth 4 改為 echo hi（路徑解析進 cwd）。
- oh-my-moda/crates/oh-my-moda-agent/tests/test_plan_mode.rs：read 路徑由 /tmp/test.txt 改為相對路徑 test.txt。
- docs/notes/swe/D-028.md：新增本輪修正筆記（與修正同一 commit）。

## git log --oneline main..HEAD
5f2fa7897 D-028: 修復 SA-078 跨工作樹寫入缺陷，綁定 worktree 根於 cwd
a2ad029e1 D-028: 修正 worktree 隔離 cwd 偵測誤封測試存取

## 驗收條件
- cargo check --workspace --tests：無 error、無新增 warning。
- cargo test --workspace --no-fail-fast：全工作區通過；前述六項失敗測試現皆 PASS。
- CI 仍為最終判定。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #309 1a41032c4dca2d0f67ae2757a360540a549e0d0f（pr_merge.py）
