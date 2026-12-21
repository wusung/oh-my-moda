**Task ID:** D-067
**PR:** #572 https://github.com/wusung/oh-my-moda/pull/572
**分支：** D-067-swe-20262143
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262143
**Head：** 33f8717ea2c55d1e6afa587a47d4b7a650368439
**標題：** D-067: 修正 PR #572 CI FAIL，loop_/tests.rs read /tmp/x 斷言同步 D-067 cwd 外唯讀回 Prompt
**開立：** task_pr.py 2026-12-21 21:20:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-067
分支: D-067-swe-20262143
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262143/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-067-swe-20262153.md

git log --oneline main..HEAD:
33f8717ea D-067: 修正 PR #572 CI FAIL，loop_/tests.rs read /tmp/x 斷言同步 D-067 cwd 外唯讀回 Prompt
d5d662ce6 D-067: 修正 PR lint 失敗，把 decide 矩陣測試移出 permission/tests.rs
59fcdb307 D-067: default/acceptEdits ReadOnly 僅在工作目錄內放行，範圍外回 Prompt

本次修正與原因：
PR #572 CI FAIL（run 50788147344），job=scripts-e2e，CI NEWFAIL：
oh_my_moda_agent::loop_::tests::test_permission_checking（run=50788147344，base=50719036442）。
D-067 讓 default/acceptEdits/Plan 下 cwd 外唯讀回 Prompt（REQ-153），但 loop_/tests.rs
的 test_permission_checking 仍斷言 read /tmp/x（cwd 外）為 Decision::Allow，與新
決策矩陣衝突而失敗。

修法（不改行為）：
- loop_/tests.rs：把 Manual/AcceptEdits/Plan 三處 read /tmp/x 的斷言由 gate_is_allow
  改為 gate_requires_prompt（Decision::Prompt），同步 D-067 的 cwd 外唯讀回 Prompt。
- docs/notes/swe/D-067.md：新增本輪筆記（退回項目、根因、教訓）。
- docs/notes/swe/D-067.md：新增本輪筆記（退回項目、根因、教訓）。

本機驗證（均通過）：
- python3 -I scripts/py/module_lint.py --base "$(git merge-base main HEAD)" -> MODULE-LINT OK 508
- cargo check --workspace --tests -> Finished，0 error
- cargo test --workspace --no-fail-fast：loop_ 62 passed，permission 96 passed；
  oh-my-moda-agent auth 與 cli auth_status 失敗為預先存在環境問題（OMMD_AUTH_TOKEN
  vs OMMD_API_KEY），與 permission 決策無關。

驗收條件（維持不變）：
- default（manual）與 acceptEdits 下 ReadOnly（read／glob／grep）只在 cwd／--add-dir／permissions.additionalDirectories 內自動放行，範圍外回 Prompt；plan 模式同理（REQ-153）。
- auto 維持 cwd 外唯讀放行（REQ-289 OQ-5）。
- cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 通過；commit 訊息含 D-067；以 task_pr.py open D-067 開 task PR（不直接執行 gh）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #572 5eb99ab483cc045301b6d27e6ef867e728027250（pr_merge.py）
